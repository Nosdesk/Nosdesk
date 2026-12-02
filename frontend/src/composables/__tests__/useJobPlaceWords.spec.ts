import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref, type ComputedRef, type Ref } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'

// A row on My day has room for a town, or a site's name. Sites answer from
// the pool; an unnamed address is read over REST, for staff only.

const places = vi.hoisted(() => ({ getTicketPlace: vi.fn() }))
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

import { JOB_PLACE_ADDRESSES_MAX, useJobPlaceWords, type JobPlaces } from '@/composables/useJobPlaceWords'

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

function copy(ticketId: number, extra: Record<string, unknown> = {}) {
  return {
    ticket_id: ticketId,
    site_id: null,
    location_id: null,
    label: null,
    street: '27 Earl St',
    city: 'Windsor',
    region: 'VIC',
    postal_code: '3181',
    country: 'AU',
    address: '27 Earl St, Windsor VIC 3181',
    latitude: -37.8561,
    longitude: 144.9921,
    precision: 'house',
    place_confirmed: true,
    ...extra,
  }
}

let wrapper: VueWrapper | null = null
let result: ComputedRef<JobPlaces>

async function use(ids: Ref<number[]>): Promise<void> {
  const Host = defineComponent({
    setup() {
      result = useJobPlaceWords(ids)
      return () => h('div')
    },
  })
  wrapper = mountWithProviders(Host, {}, {}, [PiniaColada])
  await flushPromises()
}

beforeEach(() => {
  env.staff = true
  places.getTicketPlace.mockReset()
  places.getTicketPlace.mockImplementation((id: number) => Promise.resolve(copy(id)))
  applyWorkspaceFeatures({ places: 'shown' })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  resetWorkspaceFeatures()
})

describe('useJobPlaceWords', () => {
  it('names the site in place of a town, from the pool alone', async () => {
    site(1, 'Head office')
    placed(506, 1)
    await use(ref([506]))
    expect(result.value.get(506)).toMatchObject({ town: 'Head office', street: '40 Moray St, Southbank VIC 3006' })
    expect(result.value.get(506)?.maps).toContain('-37.827500,144.960100')
    expect(places.getTicketPlace).not.toHaveBeenCalled()
  })

  it('reads an unnamed address over REST for its town and street', async () => {
    placed(412, null)
    await use(ref([412]))
    expect(places.getTicketPlace).toHaveBeenCalledWith(412)
    expect(result.value.get(412)).toMatchObject({ town: 'Windsor', street: '27 Earl St' })
  })

  it('sends the address text to the maps app for an approximate pin', async () => {
    placed(413, null)
    places.getTicketPlace.mockResolvedValue(copy(413, { street: 'Earl St', address: 'Earl St, Windsor VIC 3181', precision: 'street' }))
    await use(ref([413]))
    const maps = result.value.get(413)?.maps ?? ''
    expect(decodeURIComponent(maps)).toContain('Earl St, Windsor VIC 3181')
    expect(maps).not.toContain('-37.856100')
  })

  it('reads a bounded number of addresses, and only for the jobs on the list', async () => {
    const ids = Array.from({ length: JOB_PLACE_ADDRESSES_MAX + 5 }, (_, i) => i + 1)
    for (const id of ids) placed(id, null)
    placed(900, null)
    await use(ref(ids))
    expect(places.getTicketPlace).toHaveBeenCalledTimes(JOB_PLACE_ADDRESSES_MAX)
    expect(places.getTicketPlace).not.toHaveBeenCalledWith(900)
    expect(result.value.size).toBe(JOB_PLACE_ADDRESSES_MAX)
  })

  it('leaves out an address that could not be read, without failing the rest', async () => {
    placed(1, null)
    placed(2, null)
    places.getTicketPlace.mockImplementation((id: number) => (id === 1 ? Promise.reject(new Error('gone')) : Promise.resolve(copy(id))))
    await use(ref([1, 2]))
    expect(result.value.has(1)).toBe(false)
    expect(result.value.get(2)?.town).toBe('Windsor')
  })

  it('gives a home that is a site its name and no street', async () => {
    site(2, 'Raman house', { residential: true, address: null, latitude: null, longitude: null, has_pin: false })
    placed(7, 2)
    await use(ref([7]))
    expect(result.value.get(7)).toEqual({ town: 'Raman house', street: null, maps: null })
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
    expect(places.getTicketPlace).not.toHaveBeenCalled()
  })

  it('gives nothing while Places is off', async () => {
    applyWorkspaceFeatures({ places: 'off' })
    site(1, 'Head office')
    placed(506, 1)
    placed(412, null)
    await use(ref([506, 412]))
    expect(result.value.size).toBe(0)
    expect(places.getTicketPlace).not.toHaveBeenCalled()
  })
})
