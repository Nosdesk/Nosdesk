import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { brief, seedJob, seedPlaces } from './placesTestKit'

// A site's page reads in a fixed order: where it is, how to get in, what
// is here now, what happened here. A location inside is the same page,
// narrowed. The notes are staff-only and second on the page.

const places = vi.hoisted(() => ({
  listSites: vi.fn(),
  getSite: vi.fn(),
  siteBrief: vi.fn(),
  locationBrief: vi.fn(),
  siteTimeline: vi.fn(),
  locationTimeline: vi.fn(),
  listContacts: vi.fn(),
  getTicketPlace: vi.fn(),
  updateSite: vi.fn(),
  updateLocation: vi.fn(),
  restoreSite: vi.fn(),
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
const env = vi.hoisted(() => ({ map: { value: true }, narrow: { value: false }, staff: true }))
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
  return { useMobileDetection: () => ({ isMobile: computed(() => env.narrow.value), windowWidth: { value: 1280 } }) }
})
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: env.staff }) }))
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({ name: 'LocationMap', setup: () => () => h('div', { 'data-testid': 'map-stub' }) }),
}))

import PlaceView from '@/views/PlaceView.vue'

let wrapper: VueWrapper | null = null
let router: Router

async function mountAt(path: string): Promise<VueWrapper> {
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/places/:id(\\d+)/:locationId(\\d+)?', name: 'place-view', component: PlaceView, props: true },
      { path: '/:pathMatch(.*)*', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()
  const params = router.currentRoute.value.params
  wrapper = mountWithProviders(PlaceView, { id: params.id, locationId: params.locationId || undefined }, {}, [PiniaColada, router])
  await flushPromises()
  return wrapper
}

/** Where a piece of the page sits among the others, top to bottom. */
function order(w: VueWrapper, selectors: string[]): number[] {
  const all = [...w.element.querySelectorAll('*')]
  return selectors.map((s) => all.indexOf(w.element.querySelector(s)!))
}

beforeEach(() => {
  env.map.value = true
  env.narrow.value = false
  env.staff = true
  places.listSites.mockResolvedValue({ sites: [], next_cursor: null })
  places.getSite.mockResolvedValue({ id: 1, name: 'Head office', notes: 'Loading dock on Lennox St.' })
  places.siteBrief.mockResolvedValue(brief())
  places.locationBrief.mockResolvedValue(
    brief({
      subject: { kind: 'location', id: 13 },
      identity: { ...brief().identity, label: 'Head office › Level 1 › Studio B', location: { id: 13, name: 'Studio B', kind: null, archived: false } },
      here_now: { counts: { assets: 1, open_tickets: 1, standins: 0 }, assets: [], open_tickets: [], standins: [] },
    }),
  )
  const page = {
    entries: [
      { key: 'k1', asset_id: null, day: '2026-03-01', at: null, recorded_at: null, recorded_by: null, actor_uuid: null, source: 'marker', kind: 'added', data: { location_id: null, name: 'Head office' } },
    ],
    next_cursor: 'c1',
  }
  places.siteTimeline.mockResolvedValue(page)
  places.locationTimeline.mockResolvedValue({ ...page, next_cursor: null })
  places.listContacts.mockResolvedValue([])
  places.updateSite.mockResolvedValue({})
  applyWorkspaceFeatures({ places: 'shown', maps: 'shown' })
  seedPlaces()
  seedJob(400, 412, 'Lens fault on Camera 2', 1, 13)
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  resetWorkspaceFeatures()
  document.body.innerHTML = ''
  vi.clearAllMocks()
})

describe('the site page', () => {
  it('reads where it is, how to get in, what is here now, then what happened here', async () => {
    const w = await mountAt('/places/1')
    const at = order(w, [
      '[data-testid="place-address"]',
      '[data-testid="place-notes"]',
      '#place-here-title',
      '#place-tickets',
      '#place-assets',
      '[data-testid="place-timeline"]',
    ])
    expect(at.every((i) => i >= 0)).toBe(true)
    expect([...at].sort((a, b) => a - b)).toEqual(at)
    expect(w.find('[data-testid="place-address"]').text()).toBe('14 Church St, Richmond VIC 3121')
    expect(w.find('[data-testid="place-notes"]').text()).toContain('Loading dock on Lennox St.')
  })

  it('lists the open tickets and the assets here, grouped by location', async () => {
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="place-tickets"]').text()).toContain('Lens fault on Camera 2')
    expect(w.find('[data-testid="place-tickets"]').text()).toContain('Level 1 › Studio B')
    const assets = w.find('[data-testid="place-assets"]')
    expect(assets.findAll('h3').map((h) => h.text())).toEqual(['Level 1 › Studio B', 'Level 2'])
    expect(assets.text()).toContain('Camera 1')
    expect(assets.text()).toContain('Projector')
  })

  it('puts the map and the Inside tree in the rail, and choosing a location narrows the page', async () => {
    const w = await mountAt('/places/1')
    const rail = w.find('[data-testid="place-rail"]')
    expect(rail.find('[data-testid="map-stub"]').exists()).toBe(true)
    expect(rail.findAll('[role="treeitem"]').map((r) => r.find('span.truncate').text())).toEqual(['Level 1', 'Studio B', 'Level 2'])
    await rail.find('[data-row="loc:13"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/places/1/13')
  })

  it('draws no map with the map off, and still says where it is', async () => {
    env.map.value = false
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.find('[data-testid="place-move-pin"]').exists()).toBe(false)
    expect(w.find('[data-testid="place-address"]').exists()).toBe(true)
  })

  it('says a pin is approximate in words, with its reason', async () => {
    places.siteBrief.mockResolvedValue(brief({ where: { ...brief().where, precision: 'street', approximate: true } }))
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="place-approximate"]').text()).toBe('location-map-approximate-street')
  })

  it('says a site has no fixed address, and offers no pin', async () => {
    places.siteBrief.mockResolvedValue(
      brief({ where: { ...brief().where, address: null, latitude: null, longitude: null, precision: null }, gaps: ['no_address', 'no_pin'] }),
    )
    const w = await mountAt('/places/2')
    expect(w.text()).toContain('places-no-fixed-address')
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.find('[data-testid="place-move-pin"]').exists()).toBe(false)
    expect(w.find('[data-testid="place-assets-empty"]').exists()).toBe(true)
  })

  it('pages the timeline by cursor', async () => {
    const w = await mountAt('/places/1')
    expect(places.siteTimeline).toHaveBeenCalledWith(1, { before: undefined })
    places.siteTimeline.mockResolvedValue({ entries: [], next_cursor: null })
    await w.find('[data-testid="place-timeline-older"]').trigger('click')
    await flushPromises()
    expect(places.siteTimeline).toHaveBeenLastCalledWith(1, { before: 'c1' })
    expect(w.find('[data-testid="place-timeline-older"]').exists()).toBe(false)
  })
})

describe('an archived site', () => {
  it('opens for staff, says it is archived, and offers Restore', async () => {
    places.siteBrief.mockResolvedValue(
      brief({ gaps: ['archived'], identity: { ...brief().identity, site: { ...brief().identity.site!, archived: true } } }),
    )
    places.restoreSite.mockResolvedValue({})
    const w = await mountAt('/places/1')
    expect(w.text()).toContain('places-archived-note')
    await w.find('[data-testid="place-menu"]').trigger('click')
    await flushPromises()
    const restore = [...document.body.querySelectorAll('button, [role="menuitem"]')].find((b) =>
      b.textContent?.includes('places-menu-restore'),
    ) as HTMLElement | undefined
    expect(restore).toBeDefined()
    expect(document.body.textContent).not.toContain('places-menu-archive')
    restore!.click()
    await flushPromises()
    expect(places.restoreSite).toHaveBeenCalledWith(1)
  })
})

describe('the notes about getting in', () => {
  it('are edited in place by staff and saved to the site', async () => {
    const w = await mountAt('/places/1')
    await w.find('[data-testid="place-notes-edit"]').trigger('click')
    await w.find('[data-testid="place-notes"] textarea').setValue('Ring the bell.')
    await w.find('[data-testid="place-notes"] form').trigger('submit')
    await flushPromises()
    expect(places.updateSite).toHaveBeenCalledWith(1, { notes: 'Ring the bell.' })
  })

  it('offer one line to add them when empty', async () => {
    places.siteBrief.mockResolvedValue(brief({ getting_in: { notes: [] } }))
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="place-notes-add"]').text()).toBe('places-notes-add')
  })

  it('are not drawn at all when empty and the viewer can’t edit', async () => {
    env.staff = false
    places.siteBrief.mockResolvedValue(brief({ getting_in: { notes: [] } }))
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="place-notes"]').exists()).toBe(false)
    expect(w.find('[data-testid="place-menu"]').exists()).toBe(false)
  })
})

describe('a location inside a site', () => {
  it('is the same page narrowed: its own brief and timeline, and only what is inside it', async () => {
    const w = await mountAt('/places/1/13')
    expect(places.locationBrief).toHaveBeenCalledWith(13)
    expect(places.locationTimeline).toHaveBeenCalledWith(13, { before: undefined })
    expect(places.siteBrief).not.toHaveBeenCalled()
    const assets = w.find('[data-testid="place-assets"]')
    expect(assets.text()).toContain('Camera 1')
    expect(assets.text()).not.toContain('Projector')
    // Its path, with each level above it a way back up.
    expect(w.find('a[href="/places/1"]').text()).toBe('Head office')
    expect(w.find('a[href="/places/1/10"]').text()).toBe('Level 1')
  })
})

describe('a narrow screen', () => {
  it('folds the rail into the column, the map first, and Inside rows push the page', async () => {
    env.narrow.value = true
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="place-rail"]').exists()).toBe(false)
    const at = order(w, ['[data-testid="place-map"]', '[data-testid="place-address"]', '[data-testid="place-notes"]', '#place-inside-title-narrow', '#place-assets'])
    expect([...at].sort((a, b) => a - b)).toEqual(at)
    // One level at a time.
    expect(w.findAll('[role="treeitem"]').map((r) => r.find('span.truncate').text())).toEqual(['Level 1', 'Level 2'])
  })
})

describe('with Places turned off', () => {
  it('says so and asks the server nothing', async () => {
    applyWorkspaceFeatures({ places: 'off' })
    const w = await mountAt('/places/1')
    expect(w.find('[data-testid="places-off"]').exists()).toBe(true)
    expect(places.siteBrief).not.toHaveBeenCalled()
    expect(places.siteTimeline).not.toHaveBeenCalled()
  })
})
