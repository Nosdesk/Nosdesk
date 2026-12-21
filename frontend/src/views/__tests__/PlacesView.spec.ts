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
  pins: vi.fn(),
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
const mapCalls = vi.hoisted(() => ({ setView: vi.fn(), fit: vi.fn() }))
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({
    name: 'LocationMap',
    inheritAttrs: false,
    props: { pins: Array, selected: String, highlighted: String, cooperative: { type: Boolean, default: true }, selectable: Boolean, tileSource: Object, centerPin: Boolean },
    emits: ['update:selected', 'update:highlighted', 'view', 'center'],
    setup(props, { expose }) {
      // What a host may ask of the map once it is up.
      expose({ setView: mapCalls.setView, fit: mapCalls.fit, view: () => ({ center: { lat: -37.8, lon: 144.9 }, zoom: 10 }) })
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
  mapCalls.setView.mockReset()
  mapCalls.fit.mockReset()
  places.listSites.mockResolvedValue({ sites: [], next_cursor: null })
  places.siteBrief.mockResolvedValue(brief())
  places.locationBrief.mockResolvedValue(brief())
  places.ticketPlaceBrief.mockResolvedValue(brief({ subject: { kind: 'ticket', id: 400 } }))
  places.pins.mockResolvedValue({ sites: [], locations: [], jobs: [], truncated: false })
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

  it('choosing a site goes to it on the map, and going back returns to the view left', async () => {
    seedPlaces()
    const w = await mountAt()
    await w.find('[data-row="site:1"]').trigger('click')
    await flushPromises()
    expect(mapCalls.setView).toHaveBeenCalledTimes(1)
    const [center, zoom] = mapCalls.setView.mock.calls[0]
    const pin = (mapProps.value!.pins as { id: string; lat: number; lon: number }[]).find((p) => p.id === 'site:1')!
    expect(center).toEqual({ lat: pin.lat, lon: pin.lon })
    expect(zoom).toBeGreaterThanOrEqual(13)
    await w.find('[data-testid="places-back"]').trigger('click')
    await flushPromises()
    expect(mapCalls.setView).toHaveBeenLastCalledWith({ lat: -37.8, lon: 144.9 }, 10)
  })

  it('opened on a chosen site, goes to it once the map has its first view', async () => {
    seedPlaces()
    const w = await mountAt('/places?site=1')
    expect(mapCalls.setView).not.toHaveBeenCalled()
    w.findComponent({ name: 'LocationMap' }).vm.$emit('view', {
      center: { lat: -37.8, lon: 144.9 },
      zoom: 10,
      bounds: { north: -37, south: -38.5, west: 144, east: 146 },
    })
    await flushPromises()
    expect(mapCalls.setView).toHaveBeenCalledTimes(1)
  })

  it('draws a home’s pin from the pins read, since no sync row carries it', async () => {
    pool.upsert('site', 9, {
      id: 9, name: 'Raman house', code: null, kind: null, status: 'active', residential: true, time_zone: null,
      has_pin: true, precision: 'house', place_confirmed: true, address: null, latitude: null, longitude: null,
      archived_at: null, updated_at: '2026-12-01T00:00:00Z',
    })
    places.pins.mockResolvedValue({
      sites: [{ id: 9, name: 'Raman house', client_id: null, latitude: -37.8561, longitude: 144.9921, precision: 'house', place_confirmed: true, address: '27 Earl St, Windsor VIC 3181', city: 'Windsor', residential: true }],
      locations: [],
      jobs: [],
      truncated: false,
    })
    const w = await mountAt()
    expect(places.pins).toHaveBeenCalledWith({ layers: ['sites', 'locations', 'jobs', 'suggested'] })
    expect((mapProps.value!.pins as { id: string; lat: number }[]).find((p) => p.id === 'site:9')?.lat).toBe(-37.8561)
    expect(w.find('[data-row="site:9"]').text()).toContain('Windsor')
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
    places.pins.mockResolvedValue({
      sites: [],
      locations: [],
      truncated: false,
      jobs: [
        {
          key: 'address:v1:abc',
          site_id: null,
          address_hash: 'v1:abc',
          street: '12 High St',
          city: 'Windsor',
          address: '12 High St, Windsor',
          latitude: -37.85,
          longitude: 144.99,
          precision: 'house',
          place_confirmed: true,
          residential: true,
          jobs: [{ ticket_id: 400, location_id: null }],
        },
      ],
    })
    const w = await mountAt()
    expect(w.findAll('[role="radio"]')).toHaveLength(0)
    expect(w.find('[data-row="job:400"]').text()).toContain('Windsor')
    expect((mapProps.value!.pins as { id: string }[]).map((p) => p.id)).toEqual(['job:400'])
  })
})

describe('a suggested place in Jobs', () => {
  const suggestion = (key: string, siteId: number | null, ticketId: number) => ({
    key, site_id: siteId, address_hash: siteId ? null : 'v1:abc', street: '12 High St', city: 'Windsor',
    address: '12 High St, Windsor', latitude: -37.85, longitude: 144.99, precision: 'house', place_confirmed: true,
    residential: !siteId, jobs: [{ ticket_id: ticketId, location_id: null }],
  })
  /** An open job with no place. */
  function seedUnplaced(id: number, number: number, title: string): void {
    seedJob(id, number, title, null)
    pool.remove('ticket_place', id)
  }

  it('is listed and drawn as a suggestion, and its summary asks for no brief', async () => {
    seedPlaces()
    seedJob(399, 411, 'Lens fault on Camera 2', 1)
    seedUnplaced(400, 412, 'Leaking tap')
    places.pins.mockResolvedValue({ sites: [], locations: [], jobs: [], truncated: false, suggested: [suggestion('address:v1:abc', null, 400)] })
    const w = await mountAt('/places?show=jobs')
    expect(w.find('[data-row="job:400"]').text()).toContain('job-place-suggested')
    expect(mapProps.value!.pins).toMatchObject([{ id: 'site:1' }, { id: 'job:400', suggested: true }])
    await w.find('[data-row="job:400"]').trigger('click')
    await flushPromises()
    const summary = w.find('[data-testid="place-summary"]')
    expect(summary.find('h2').text()).toBe('12 High St, Windsor')
    expect(summary.find('[data-testid="place-suggested"]').exists()).toBe(true)
    expect(summary.text()).toContain('places-open-ticket')
    expect(places.ticketPlaceBrief).not.toHaveBeenCalled()
  })

  it('brings no Jobs list to a workspace that has placed no job', async () => {
    seedPlaces()
    seedUnplaced(400, 412, 'Leaking tap')
    places.pins.mockResolvedValue({ sites: [], locations: [], jobs: [], truncated: false, suggested: [suggestion('address:v1:abc', null, 400)] })
    const w = await mountAt()
    expect(w.findAll('[role="radio"]')).toHaveLength(0)
    expect(w.text()).not.toContain('Leaking tap')
  })

  it('shares the pin of a job saved at the same site, which stays a saved place, and adds nothing to its count', async () => {
    seedPlaces()
    seedJob(400, 412, 'Lens fault on Camera 2', 1)
    seedUnplaced(401, 418, 'Projector won’t wake')
    const before = (await mountAt()).find('[data-row="site:1"]').text()
    wrapper!.unmount()
    places.pins.mockResolvedValue({ sites: [], locations: [], jobs: [], truncated: false, suggested: [suggestion('site:1', 1, 401)] })
    const w = await mountAt('/places?show=jobs')
    const pins = mapProps.value!.pins as { id: string; suggested?: boolean }[]
    expect(pins.map((p) => [p.id, !!p.suggested])).toEqual([['site:1', false]])
    expect(rowNames(w)).toHaveLength(2)
    await router.push('/places')
    await flushPromises()
    expect(w.find('[data-row="site:1"]').text()).toBe(before)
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

describe('Places with typed locations to sort', () => {
  // Assets from 1.1 carry where they are as text. Until a place holds them,
  // Places says so and offers the way; once none is left, it says nothing.
  const typedAsset = (id: number, location: string, siteId: number | null = null) =>
    pool.upsert('asset', id, { id, name: `Asset ${id}`, asset_tag: null, status: 'in_service', site_id: siteId, location_id: null, location })
  const sortModal = (w: VueWrapper) => w.findComponent({ name: 'TypedLocationsModal' })

  it('an upgraded workspace with nothing placed is offered the sort, which opens on the strings', async () => {
    typedAsset(200, 'Server room')
    typedAsset(201, ' server ROOM ')
    typedAsset(202, 'Head office L2')
    const w = await mountAt()
    const empty = w.find('[data-testid="places-empty"]')
    expect(empty.find('[data-testid="places-empty-typed"]').text()).toContain('places-empty-typed')
    expect(sortModal(w).props('show')).toBe(false)
    await empty.find('[data-testid="places-sort-typed"]').trigger('click')
    await flushPromises()
    expect(sortModal(w).props('show')).toBe(true)
    expect((sortModal(w).props('rows') as { text: string }[]).map((r) => r.text)).toEqual(['Head office L2', 'Server room'])
  })

  it('beside sites and jobs, is one quiet line at the foot of either segment', async () => {
    seedPlaces()
    seedJob(400, 412, 'Lens fault', 1)
    typedAsset(200, 'Server room')
    const w = await mountAt()
    expect(w.find('[data-testid="places-foot"] [data-testid="places-sort-typed"]').text()).toContain('places-typed-foot')
    await router.push({ query: { show: 'jobs' } })
    await flushPromises()
    expect(w.find('[data-testid="places-foot"] [data-testid="places-sort-typed"]').exists()).toBe(true)
  })

  it('says nothing once every asset with typed text is at a site', async () => {
    seedPlaces()
    typedAsset(200, 'Server room', 1)
    const w = await mountAt()
    expect(w.find('[data-testid="places-sort-typed"]').exists()).toBe(false)
    expect(sortModal(w).exists()).toBe(true)
    expect(sortModal(w).props('rows')).toEqual([])
  })

  it('on a phone, an empty page with strings to sort opens its sheet at half', async () => {
    env.phone.value = true
    typedAsset(200, 'Server room')
    const w = await mountAt()
    expect(w.find('[data-testid="places-sheet"]').attributes('data-detent')).toBe('half')
    expect(w.find('[data-testid="places-sort-typed"]').exists()).toBe(true)
  })
})

describe('homes that don’t say who lives there', () => {
  const home = (id: number, name: string, extra: Record<string, unknown> = {}) =>
    pool.upsert('site', id, {
      id, name, code: null, kind: null, status: 'active', residential: true, resident_missing: true, time_zone: null,
      has_pin: false, precision: null, place_confirmed: null, address: null, latitude: null, longitude: null,
      archived_at: null, updated_at: '2026-12-01T00:00:00Z', ...extra,
    })

  it('are counted at the foot, listed alone on a tap, and the list comes back once the last is named', async () => {
    seedPlaces()
    home(9, 'Raman house')
    home(10, 'Okafor house', { resident_missing: false })
    const w = await mountAt()
    const toggle = () => w.find('[data-testid="places-homes-toggle"]')
    expect(toggle().text()).toContain('places-homes-foot')
    await toggle().trigger('click')
    await flushPromises()
    expect(rowNames(w)).toEqual(['Raman house'])
    pool.patch('site', 9, { resident_missing: false })
    await flushPromises()
    expect(toggle().exists()).toBe(false)
    expect(rowNames(w)).toContain('Head office')
  })

  it('say nothing when each is named', async () => {
    seedPlaces()
    home(10, 'Okafor house', { resident_missing: false })
    const w = await mountAt()
    expect(w.find('[data-testid="places-homes-toggle"]').exists()).toBe(false)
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

  it('goes to a client’s site chosen with no client chosen, rather than fitting the client’s sites', async () => {
    seedClients()
    const w = await mountAt()
    w.findComponent({ name: 'LocationMap' }).vm.$emit('view', {
      center: { lat: -37.8, lon: 144.9 },
      zoom: 10,
      bounds: { north: -37, south: -38.5, west: 144, east: 146 },
    })
    await flushPromises()
    // Find, a link and search all arrive as the chosen site in the address.
    await router.push('/places?site=1')
    await flushPromises()
    const pin = (mapProps.value!.pins as { id: string; lat: number; lon: number }[]).find((p) => p.id === 'site:1')!
    expect(mapCalls.setView).toHaveBeenLastCalledWith({ lat: pin.lat, lon: pin.lon }, expect.any(Number))
    expect(mapCalls.fit).not.toHaveBeenCalled()
  })

  it('still fits the map to a client’s sites when the client itself is chosen', async () => {
    seedClients()
    const w = await mountAt()
    w.findComponent({ name: 'LocationMap' }).vm.$emit('view', {
      center: { lat: -37.8, lon: 144.9 },
      zoom: 10,
      bounds: { north: -37, south: -38.5, west: 144, east: 146 },
    })
    await flushPromises()
    await router.push('/places?client=7')
    await flushPromises()
    expect(mapCalls.fit).toHaveBeenCalledTimes(1)
  })
})
