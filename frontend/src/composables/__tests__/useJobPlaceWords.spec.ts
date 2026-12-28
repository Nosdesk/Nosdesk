import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref, type ComputedRef, type Ref } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'

// A row on My day has room for a town, or a site's name. Sites answer from
// the pool; an unnamed address comes from the map's jobs layer, one read
// for every open job, for staff only.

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
const env = vi.hoisted(() => ({ staff: true }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: env.staff }) }))

import { useJobPlaceWords, type JobPlaces } from '@/composables/useJobPlaceWords'

const NOW = '2026-12-01T00:00:00Z'

function site(id: number, name: string, extra: Record<string, unknown> = {}): void {
  pool.upsert('site', id, {
    id,
    name,
    code: null,
    kind: null,
    status: 'active',
    residential: false,
    time_zone: null,
    has_pin: true,
    precision: 'house',
    place_confirmed: true,
    address: '40 Moray St, Southbank VIC 3006',
    latitude: -37.8275,
    longitude: 144.9601,
    archived_at: null,
    updated_at: NOW,
    ...extra,
  })
}

function placed(ticketId: number, siteId: number | null): void {
  pool.upsert('ticket_place', ticketId, {
    ticket_id: ticketId,
    site_id: siteId,
    location_id: null,
    origin: siteId ? 'site' : 'typed',
    residential: false,
    has_point: true,
    precision: 'house',
    updated_at: NOW,
  })
}

/** The jobs at one unnamed address, as the map's jobs layer groups them. */
function group(ticketIds: number[], extra: Record<string, unknown> = {}) {
  return {
    key: `address:v1:${ticketIds[0]}`,
    site_id: null,
    address_hash: `v1:${ticketIds[0]}`,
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

function layer(...groups: ReturnType<typeof group>[]) {
  places.pins.mockResolvedValue({ sites: [], locations: [], jobs: groups, truncated: false })
}

let wrapper: VueWrapper | null = null
let result: ComputedRef<JobPlaces>

async function use(ids: Ref<number[]>, options: { suggestions?: boolean } = {}): Promise<void> {
  const Host = defineComponent({
    setup() {
      result = useJobPlaceWords(ids, options)
      return () => h('div')
    },
  })
  wrapper = mountWithProviders(Host, {}, {}, [PiniaColada])
  await flushPromises()
}

beforeEach(() => {
  env.staff = true
  places.pins.mockReset()
  layer()
  applyWorkspaceFeatures({ places: 'shown' })
})

afterEach(() => {
  vi.useRealTimers()
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  resetWorkspaceFeatures()
})

describe('useJobPlaceWords', () => {
  it('names the site in place of a town, with its address from the pool', async () => {
    site(1, 'Head office')
    placed(506, 1)
    await use(ref([506]))
    expect(result.value.get(506)).toMatchObject({ town: 'Head office', street: '40 Moray St, Southbank VIC 3006' })
    expect(result.value.get(506)?.maps).toContain('-37.827500,144.960100')
  })

  it('reads an unnamed address from the jobs layer for its town and street', async () => {
    placed(412, null)
    layer(group([412]))
    await use(ref([412]))
    expect(places.pins).toHaveBeenCalledWith({ layers: ['sites', 'locations', 'jobs', 'suggested'] })
    expect(result.value.get(412)).toMatchObject({ town: 'Windsor', street: '27 Earl St' })
  })

  it('sends the address text to the maps app for an approximate pin', async () => {
    placed(413, null)
    layer(group([413], { street: 'Earl St', address: 'Earl St, Windsor VIC 3181', precision: 'street' }))
    await use(ref([413]))
    const maps = result.value.get(413)?.maps ?? ''
    expect(decodeURIComponent(maps)).toContain('Earl St, Windsor VIC 3181')
    expect(maps).not.toContain('-37.856100')
  })

  it('asks once however many jobs are on the list, and gives each job at one address its words', async () => {
    const ids = Array.from({ length: 45 }, (_, i) => i + 1)
    for (const id of ids) placed(id, null)
    layer(group(ids))
    await use(ref(ids))
    expect(places.pins).toHaveBeenCalledTimes(1)
    expect(result.value.size).toBe(45)
    expect(result.value.get(45)?.town).toBe('Windsor')
  })

  it('says a town with no pin yet, and sends the address to the maps app', async () => {
    placed(414, null)
    layer(group([414], { latitude: null, longitude: null, precision: null, place_confirmed: null }))
    await use(ref([414]))
    expect(result.value.get(414)?.town).toBe('Windsor')
    expect(decodeURIComponent(result.value.get(414)?.maps ?? '')).toContain('27 Earl St, Windsor VIC 3181')
  })

  it('leaves out a job the layer does not hold, without failing the rest', async () => {
    placed(1, null)
    placed(2, null)
    layer(group([2]))
    await use(ref([1, 2]))
    expect(result.value.has(1)).toBe(false)
    expect(result.value.get(2)?.town).toBe('Windsor')
  })

  it('gives a home that is a site its name, and its street once the layer has it', async () => {
    site(2, 'Raman house', { residential: true, address: null, latitude: null, longitude: null, has_pin: false })
    placed(7, 2)
    await use(ref([7]))
    expect(result.value.get(7)).toEqual({ town: 'Raman house', street: null, maps: null })
    wrapper?.unmount()
    layer(group([7], { key: 'site:2', site_id: 2, address_hash: null, street: '9 Hill Rd', address: '9 Hill Rd, Kew VIC 3101' }))
    pool.upsert('ticket_place', 7, { ticket_id: 7, site_id: 2, location_id: null, origin: 'site', residential: true, has_point: true, precision: 'house', updated_at: '2026-12-02T00:00:00Z' })
    await use(ref([7]))
    await flushPromises()
    expect(result.value.get(7)).toMatchObject({ town: 'Raman house', street: '9 Hill Rd' })
    expect(result.value.get(7)?.maps).toContain('-37.856100,144.992100')
  })

  it('keeps a job at its copy once its site has moved, until someone chooses Update', async () => {
    // The pool has the site where it is now; the jobs layer draws the job
    // at the address it copied, keyed by that address (A7).
    site(1, 'Head office', { address: '18 Church St, Richmond VIC 3121', latitude: -37.8112, longitude: 145.0003 })
    placed(726, 1)
    layer(
      group([726], {
        key: 'address:v1:copy',
        site_id: 1,
        address_hash: 'v1:copy',
        street: '14 Church St',
        city: 'Richmond',
        address: '14 Church St, Richmond VIC 3121',
        latitude: -37.8116,
        longitude: 145.0003,
        residential: false,
      }),
    )
    await use(ref([726]))
    expect(result.value.get(726)).toMatchObject({ town: 'Head office', street: '14 Church St, Richmond VIC 3121' })
    expect(result.value.get(726)?.maps).toContain('-37.811600,145.000300')
    expect(decodeURIComponent(result.value.get(726)?.maps ?? '')).not.toContain('18 Church St')
  })

  describe('with suggestions', () => {
    const suggest = (...groups: ReturnType<typeof group>[]) =>
      places.pins.mockResolvedValue({ sites: [], locations: [], jobs: [], suggested: groups, truncated: false })

    it('says where a job with no place might be, marked as suggested', async () => {
      site(1, 'Depot')
      suggest(group([1], { key: 'site:1', site_id: 1, address_hash: null }), group([2]))
      await use(ref([1, 2]), { suggestions: true })
      expect(result.value.get(1)).toMatchObject({ town: 'Depot', suggested: true })
      expect(result.value.get(2)).toMatchObject({ town: 'Windsor', street: '27 Earl St', suggested: true })
    })

    it('gives way to the job’s own place the moment it has one', async () => {
      site(1, 'Depot')
      suggest(group([1]))
      await use(ref([1]), { suggestions: true })
      placed(1, 1)
      await flushPromises()
      expect(result.value.get(1)?.town).toBe('Depot')
      expect(result.value.get(1)?.suggested).toBeUndefined()
    })

    it('reads again when a job changes hands, and not when one closes', async () => {
      const ticket = (extra: Record<string, unknown> = {}) =>
        pool.upsert('ticket', 1, { id: 1, number: 1, requester_uuid: 'u-1', assignee_uuid: null, workflow_state: { category: 'backlog' }, updated_at: NOW, ...extra })
      const settle = async () => {
        await flushPromises()
        await vi.advanceTimersByTimeAsync(1000)
      }
      ticket()
      await use(ref([1]), { suggestions: true })
      expect(places.pins).toHaveBeenCalledTimes(1)
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
      // Someone else's job is no reason to ask.
      pool.upsert('ticket', 2, { id: 2, number: 2, requester_uuid: 'u-1', assignee_uuid: null, workflow_state: null, updated_at: NOW })
      await settle()
      expect(places.pins).toHaveBeenCalledTimes(1)
      ticket({ assignee_uuid: 'u-2', updated_at: '2026-12-02T00:00:00Z' })
      await settle()
      expect(places.pins).toHaveBeenCalledTimes(2)
      ticket({ assignee_uuid: 'u-2', workflow_state: { category: 'done' }, updated_at: '2026-12-03T00:00:00Z' })
      await settle()
      expect(places.pins).toHaveBeenCalledTimes(2)
      vi.useRealTimers()
    })

    it('are left out for a list that didn’t ask', async () => {
      placed(9, null)
      suggest(group([1]))
      await use(ref([1, 9]))
      expect(result.value.has(1)).toBe(false)
    })
  })

  it('asks the server nothing for a list with no placed job', async () => {
    await use(ref([1, 2]))
    expect(places.pins).not.toHaveBeenCalled()
  })

  it('has no entry for a job with no place', async () => {
    site(1, 'Head office')
    placed(506, 1)
    await use(ref([506, 507]))
    expect(result.value.has(507)).toBe(false)
  })

  it('gives a requester nothing and asks the server nothing', async () => {
    env.staff = false
    site(1, 'Head office')
    placed(506, 1)
    placed(412, null)
    await use(ref([506, 412]))
    expect(result.value.size).toBe(0)
    expect(places.pins).not.toHaveBeenCalled()
  })

  it('gives nothing while Places is off', async () => {
    applyWorkspaceFeatures({ places: 'off' })
    site(1, 'Head office')
    placed(506, 1)
    placed(412, null)
    await use(ref([506, 412]))
    expect(result.value.size).toBe(0)
    expect(places.pins).not.toHaveBeenCalled()
  })
})
