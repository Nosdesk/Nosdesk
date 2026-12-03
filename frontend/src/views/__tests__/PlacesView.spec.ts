import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { brief, seedJob, seedPlaces } from './placesTestKit'

// Places is a tree beside a live map. A row and its pin choose each other,
// the choice lives in the address, and the map pane exists only while the
// effective map is on: with it off, no map component mounts at all.

const places = vi.hoisted(() => ({
  listSites: vi.fn(),
  siteBrief: vi.fn(),
  locationBrief: vi.fn(),
  ticketPlaceBrief: vi.fn(),
  getTicketPlace: vi.fn(),
}))
vi.mock('@nosdesk/core/services/placesService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesService')>()),
  placesService: places,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
const env = vi.hoisted(() => ({ map: { value: true }, phone: { value: false }, staff: true }))
vi.mock('@/composables/usePlacesMap', async () => {
  const { computed } = await import('vue')
  return {
    usePlacesMap: () => ({
      mapOn: computed(() => env.map.value),
      tileSource: computed(() => (env.map.value ? { scheme: 'spike', base: 'https://tiles.test' } : null)),
    }),
  }
})
vi.mock('@/composables/useMobileDetection', async () => {
  const { computed } = await import('vue')
  return { useMobileDetection: () => ({ isMobile: computed(() => env.phone.value), windowWidth: { value: 1280 } }) }
})
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: env.staff }) }))
// The map as its contract: the pins it is given, and a pin someone chooses.
const mapProps = ref<Record<string, unknown> | null>(null)
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({
    name: 'LocationMap',
    inheritAttrs: false,
    props: { pins: Array, selected: String, highlighted: String, cooperative: { type: Boolean, default: true }, selectable: Boolean, tileSource: Object, centerPin: Boolean },
    emits: ['update:selected', 'update:highlighted', 'view', 'center'],
    setup(props) {
      return () => {
        if (!props.centerPin) mapProps.value = { ...props }
        return h('div', { 'data-testid': 'map-stub' })
      }
    },
  }),
}))

import PlacesView from '@/views/PlacesView.vue'

let wrapper: VueWrapper | null = null
let router: Router

async function mountAt(path = '/places'): Promise<VueWrapper> {
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/places', name: 'places', component: PlacesView },
      { path: '/:pathMatch(.*)*', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()
  wrapper = mountWithProviders(PlacesView, {}, {}, [PiniaColada, router])
  await flushPromises()
  return wrapper
}

const rowNames = (w: VueWrapper) => w.findAll('[role="treeitem"]').map((r) => r.find('span.truncate').text())

beforeEach(() => {
  env.map.value = true
  env.phone.value = false
  env.staff = true
  mapProps.value = null
  places.listSites.mockResolvedValue({ sites: [], next_cursor: null })
  places.siteBrief.mockResolvedValue(brief())
  places.locationBrief.mockResolvedValue(brief())
  places.ticketPlaceBrief.mockResolvedValue(brief({ subject: { kind: 'ticket', id: 400 } }))
  places.getTicketPlace.mockResolvedValue(null)
  applyWorkspaceFeatures({ places: 'shown', maps: 'shown' })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  resetWorkspaceFeatures()
  document.body.innerHTML = ''
  vi.clearAllMocks()
})

describe('Places with the map on', () => {
  it('draws the tree beside a map of the same sites, with the map taking the wheel', async () => {
    seedPlaces()
    const w = await mountAt()
    expect(w.find('[data-layout="desktop-map"]').exists()).toBe(true)
    expect(rowNames(w)).toEqual(['Head office', 'Van 3'])
    // Van 3 has no fixed address: a row, and no pin.
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['site:1'])
    expect(mapProps.value!.cooperative).toBe(false)
    expect(mapProps.value!.selectable).toBe(true)
  })

  it('choosing a row selects its pin, puts the choice in the address and shows the summary', async () => {
    seedPlaces()
    const w = await mountAt()
    await w.find('[data-row="site:1"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.query).toEqual({ site: '1' })
    expect(mapProps.value!.selected).toBe('site:1')
    const summary = w.find('[data-testid="place-summary"]')
    expect(summary.text()).toContain('Head office')
    expect(summary.text()).toContain('Loading dock on Lennox St.')
    expect(summary.find('[data-testid="place-open-page"]').attributes('href')).toBe('/places/1')
    expect(places.siteBrief).toHaveBeenCalledWith(1)
  })

  it('choosing a pin selects its row, and the back row returns to the list', async () => {
    seedPlaces()
    const w = await mountAt()
    w.findComponent({ name: 'LocationMap' }).vm.$emit('update:selected', 'site:1')
    await flushPromises()
    expect(router.currentRoute.value.query).toEqual({ site: '1' })
    expect(w.find('[data-testid="place-summary"]').exists()).toBe(true)
    await w.find('[data-testid="places-back"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.query).toEqual({})
    expect(w.find('[data-testid="places-list"]').exists()).toBe(true)
  })

  it('a location with no pin of its own is shown by its site’s', async () => {
    seedPlaces()
    await mountAt('/places?loc=13')
    expect(mapProps.value!.selected).toBe('site:1')
    expect(places.locationBrief).toHaveBeenCalledWith(13)
  })

  it('filters archived sites out until asked', async () => {
    seedPlaces()
    const w = await mountAt()
    expect(rowNames(w)).not.toContain('Old depot')
    await w.find('[data-testid="places-archived-toggle"]').trigger('click')
    await flushPromises()
    expect(rowNames(w).some((name) => name.startsWith('Old depot'))).toBe(true)
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toContain('site:3')
  })

  it('Find narrows the tree by name and says when nothing matches', async () => {
    seedPlaces()
    const w = await mountAt()
    await w.find('input[type="search"]').setValue('studio')
    expect(rowNames(w)).toEqual(['Head office', 'Level 1', 'Studio B'])
    await w.find('input[type="search"]').setValue('stuido')
    expect(w.find('[data-testid="places-no-match"]').exists()).toBe(true)
  })
})

describe('the Jobs segment', () => {
  it('shows with sites as a second segment, and maps the jobs', async () => {
    seedPlaces()
    seedJob(400, 412, 'Lens fault on Camera 2', 1, 13)
    const w = await mountAt('/places?show=jobs')
    expect(w.findAll('[role="radio"]')).toHaveLength(2)
    expect(rowNames(w)).toEqual(['Lens fault on Camera 2'])
    expect(w.find('[data-row="job:400"]').text()).toContain('Head office › Level 1 › Studio B')
    // A job at a site is drawn by the site's pin.
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['site:1'])
  })

  it('draws jobs at one site as one pin, which every one of them selects', async () => {
    seedPlaces()
    seedJob(400, 412, 'Lens fault on Camera 2', 1, 13)
    seedJob(401, 418, 'Projector won’t wake', 1, 14)
    const w = await mountAt('/places?show=jobs')
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['site:1'])
    await w.find('[data-row="job:401"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.query).toEqual({ show: 'jobs', job: '401' })
    expect(mapProps.value!.selected).toBe('site:1')
    // Pointing at a row lifts the pin it shares.
    await router.push('/places?show=jobs')
    await flushPromises()
    await w.find('[data-row="job:400"]').trigger('pointerenter')
    expect(mapProps.value!.highlighted).toBe('site:1')
  })

  it('a pin with several jobs chooses its site; a pin with one chooses the job', async () => {
    seedPlaces()
    seedJob(400, 412, 'Lens fault on Camera 2', 1, 13)
    seedJob(401, 418, 'Projector won’t wake', 1, 14)
    const w = await mountAt('/places?show=jobs')
    w.findComponent({ name: 'LocationMap' }).vm.$emit('update:selected', 'site:1')
    await flushPromises()
    expect(router.currentRoute.value.query).toEqual({ show: 'jobs', site: '1' })
    pool.remove('ticket_place', 401)
    await router.push('/places?show=jobs')
    await flushPromises()
    w.findComponent({ name: 'LocationMap' }).vm.$emit('update:selected', 'site:1')
    await flushPromises()
    expect(router.currentRoute.value.query).toEqual({ show: 'jobs', job: '400' })
  })

  it('is the whole list for a workspace with jobs and no sites, with no segment control', async () => {
    seedJob(400, 412, 'Leaking tap', null)
    places.getTicketPlace.mockResolvedValue({ ticket_id: 400, city: 'Windsor', address: '12 High St, Windsor', latitude: -37.85, longitude: 144.99, precision: 'house' })
    const w = await mountAt()
    expect(w.findAll('[role="radio"]')).toHaveLength(0)
    expect(w.find('[data-row="job:400"]').text()).toContain('Windsor')
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['job:400'])
  })
})

describe('Places with the map off', () => {
  it('mounts no map: the tree works alone beside the chosen place', async () => {
    env.map.value = false
    seedPlaces()
    const w = await mountAt('/places?site=1')
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.find('[data-layout="desktop-list"]').exists()).toBe(true)
    // The list stays; the summary sits where the map would.
    expect(rowNames(w)).toContain('Head office')
    expect(w.find('[data-testid="places-detail"] [data-testid="place-summary"]').exists()).toBe(true)
  })

  it('on a phone is a list, with no sheet', async () => {
    env.map.value = false
    env.phone.value = true
    seedPlaces()
    const w = await mountAt()
    expect(w.find('[data-layout="phone-list"]').exists()).toBe(true)
    expect(w.find('[data-testid="places-sheet"]').exists()).toBe(false)
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
  })
})

describe('Places on a phone with the map', () => {
  it('is the map with a sheet: a peek, half for a chosen place, full for the tree', async () => {
    env.phone.value = true
    seedPlaces()
    const w = await mountAt()
    const sheet = () => w.find('[data-testid="places-sheet"]')
    expect(sheet().attributes('data-detent')).toBe('peek')
    expect(w.find('[role="tree"]').exists()).toBe(false)
    expect(sheet().text()).toContain('places-count-sites')

    await w.find('input[type="search"]').trigger('focus')
    expect(sheet().attributes('data-detent')).toBe('full')
    expect(rowNames(w)).toEqual(['Head office', 'Van 3'])

    w.findComponent({ name: 'LocationMap' }).vm.$emit('update:selected', 'site:1')
    await flushPromises()
    expect(sheet().attributes('data-detent')).toBe('half')
    expect(sheet().find('[data-testid="place-summary"]').exists()).toBe(true)
  })
})

describe('Places with nothing to show', () => {
  it('says so in one line with one action', async () => {
    const w = await mountAt()
    const empty = w.find('[data-testid="places-empty"]')
    expect(empty.text()).toContain('places-empty')
    expect(empty.findAll('button')).toHaveLength(1)
  })

  it('turned off, says so and gives the way back, never a 404', async () => {
    applyWorkspaceFeatures({ places: 'off' })
    seedPlaces()
    const w = await mountAt()
    expect(w.find('[data-testid="places-off"]').exists()).toBe(true)
    expect(w.find('[data-testid="places-view"]').exists()).toBe(false)
    expect(places.listSites).not.toHaveBeenCalled()
  })
})

describe('Places with clients', () => {
  // Acme Freight has Head office; Van 3 stays the workspace's own.
  function seedClients(): void {
    seedPlaces()
    pool.upsert('client', 7, { id: 7, name: 'Acme Freight', code: 'ACME', archived_at: null, updated_at: '2026-12-01T00:00:00Z' })
    pool.patch('site', 1, { client_id: 7 })
  }

  it('draws no client level, and offers the way in to the first client, until there is one', async () => {
    seedPlaces()
    const w = await mountAt()
    expect(rowNames(w)).toEqual(['Head office', 'Van 3'])
    expect(w.find('[data-testid="places-add-client"]').attributes('href')).toContain('/clients')
  })

  it('puts each client above its sites, with the workspace’s own under Our places', async () => {
    seedClients()
    const w = await mountAt()
    expect(rowNames(w)).toEqual(['Acme Freight', 'places-our-places'])
    expect(w.find('[data-testid="places-add-client"]').exists()).toBe(false)
  })

  it('choosing a client shows its sites and fits the map to them alone', async () => {
    seedClients()
    pool.upsert('site', 4, { ...pool.get<Record<string, unknown>>('site', 1), id: 4, name: 'Workshop', client_id: null })
    const w = await mountAt('/places?client=7')
    const summary = w.get('[data-testid="client-summary"]')
    expect(summary.text()).toContain('Acme Freight')
    expect(summary.text()).toContain('Head office')
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['site:1'])
  })

  it('keeps the map on a client’s sites while one of them is chosen, and widens it from the workspace’s own', async () => {
    seedClients()
    pool.upsert('site', 4, { ...pool.get<Record<string, unknown>>('site', 1), id: 4, name: 'Workshop', client_id: null })
    await mountAt('/places?site=1')
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['site:1'])
    await router.push('/places?site=4')
    await flushPromises()
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id).sort()).toEqual(['site:1', 'site:4'])
  })
})
