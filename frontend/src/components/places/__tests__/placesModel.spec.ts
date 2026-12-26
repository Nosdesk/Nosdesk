import { describe, expect, it } from 'vitest'
import type { SiteLocationRow } from '@nosdesk/core/types/places'
import { pickedOutline } from '../locationCatalogue'
import {
  arrangeLocation,
  clientKey,
  countPlaces,
  countsText,
  groupCountsText,
  groupJobs,
  insideRows,
  locationPath,
  outlineText,
  OWN_KEY,
  parseKey,
  siteKey,
  sitePins,
  siteTreeRows,
  type JobView,
  type SiteView,
  type Translate,
} from '../placesModel'

// Keys stand in for their words, with the count beside them.
const t: Translate = (key, args) => (args?.count != null ? `${args.count} ${key}` : key)

function site(id: number, name: string, extra: Partial<SiteView> = {}): SiteView {
  return {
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
    address: `${id} High St, Richmond`,
    latitude: -37.8,
    longitude: 145,
    archived_at: null,
    updated_at: '2026-12-01T00:00:00Z',
    city: 'Richmond',
    ...extra,
  }
}

function loc(id: number, parent_id: number | null, name: string, sort_order = 0, site_id = 1): SiteLocationRow {
  return {
    id,
    site_id,
    parent_id,
    name,
    kind: null,
    depth: parent_id == null ? 1 : 2,
    sort_order,
    latitude: null,
    longitude: null,
    archived_at: null,
    updated_at: '2026-12-01T00:00:00Z',
  }
}

const LOCATIONS = [loc(10, null, 'Level 1', 0), loc(11, 10, 'Reception', 0), loc(12, 10, 'Studio B', 1), loc(14, null, 'Level 2', 1)]

describe('counts', () => {
  const counts = countPlaces(
    LOCATIONS,
    [
      { site_id: 1, location_id: 12 },
      { site_id: 1, location_id: 12 },
      { site_id: 1, location_id: null },
      { site_id: null, location_id: null },
    ],
    [
      { ticket_id: 1, site_id: 1, location_id: 11 },
      { ticket_id: 2, site_id: 1, location_id: 11 },
    ],
    new Set([1]),
  )

  it('count a location with everything inside it, and only open tickets', () => {
    expect(counts.sites.get(1)).toEqual({ assets: 3, tickets: 1 })
    expect(counts.locations.get(10)).toEqual({ assets: 2, tickets: 1 })
    expect(counts.locations.get(12)).toEqual({ assets: 2, tickets: 0 })
    expect(counts.locations.get(14)).toBeUndefined()
  })

  it('are said in words, with a zero left out', () => {
    expect(countsText(counts.locations.get(12), t)).toBe('2 places-count-assets')
    expect(countsText({ assets: 0, tickets: 0 }, t)).toBe('')
    expect(countsText({ assets: 1, tickets: 2 }, t, 1)).toBe(
      '1 places-count-assets · 2 places-count-open-tickets · 1 places-count-standins',
    )
  })
})

describe('the Sites tree', () => {
  const sites = [
    site(1, 'Head office'),
    site(2, 'Van 3', { address: null, city: null, has_pin: false, latitude: null, longitude: null }),
    site(3, 'Old depot', { archived_at: '2026-06-01T00:00:00Z' }),
  ]
  const counts = countPlaces(LOCATIONS, [{ site_id: 1, location_id: 12 }], [], new Set())
  const rows = (options: Partial<Parameters<typeof siteTreeRows>[4]> = {}) =>
    siteTreeRows(sites, LOCATIONS, counts, t, { expanded: new Set(), ...options })

  it('lists live sites by name, closed, each with its town and counts', () => {
    expect(rows().map((r) => [r.name, r.sub, r.open])).toEqual([
      ['Head office', 'Richmond · 1 places-count-assets', false],
      ['Van 3', 'places-no-fixed-address', undefined],
    ])
  })

  it('keeps a site with no fixed address in the tree, and gives it no pin', () => {
    expect(rows().some((r) => r.name === 'Van 3')).toBe(true)
    expect(sitePins(sites, LOCATIONS, null).map((p) => p.id)).toEqual([siteKey(1)])
  })

  it('shows archived sites only when asked', () => {
    expect(rows({ showArchived: true }).find((r) => r.name === 'Old depot')?.archived).toBe(true)
    expect(sitePins(sites, LOCATIONS, null, true)).toHaveLength(2)
  })

  it('opens a site onto its locations in outline order', () => {
    const open = rows({ expanded: new Set(['site:1', 'loc:10']) })
    expect(open.map((r) => [r.level, r.name])).toEqual([
      [0, 'Head office'],
      [1, 'Level 1'],
      [2, 'Reception'],
      [2, 'Studio B'],
      [1, 'Level 2'],
      [0, 'Van 3'],
    ])
    expect(open.find((r) => r.name === 'Studio B')?.aside).toBe('1')
  })

  it('finds a location by name and keeps the levels above it', () => {
    expect(rows({ query: 'studio' }).map((r) => r.name)).toEqual(['Head office', 'Level 1', 'Studio B'])
    expect(rows({ query: 'stuido' })).toEqual([])
  })

  it('reads a location with its path', () => {
    expect(locationPath(12, LOCATIONS).map((l) => l.name)).toEqual(['Level 1', 'Studio B'])
    expect(insideRows(LOCATIONS, counts, 10).map((r) => r.name)).toEqual(['Reception', 'Studio B'])
  })
})

describe('pins', () => {
  it('draw a pin set by hand as exact and keep what the geocoder matched otherwise', () => {
    const pins = sitePins(
      [site(1, 'By hand', { precision: 'manual', place_confirmed: null }), site(2, 'Street', { precision: 'street' })],
      [{ ...loc(20, null, 'Gatehouse'), latitude: -37.81, longitude: 145.01 }],
      1,
    )
    expect(pins.map((p) => [p.id, p.precision, p.source])).toEqual([
      ['site:1', 'house', 'manual'],
      ['site:2', 'street', null],
      // A location's own pin shows while its site is chosen.
      ['loc:20', 'house', 'manual'],
    ])
  })

  it('reads a key back, and refuses anything else', () => {
    expect(parseKey('loc:12')).toEqual({ kind: 'loc', id: 12 })
    expect(parseKey('client:3')).toEqual({ kind: 'client', id: 3 })
    expect(parseKey('rack:3')).toBeNull()
    expect(parseKey('own')).toBeNull()
    expect(parseKey('site:x')).toBeNull()
  })
})

describe('the Sites tree with clients', () => {
  // Acme Freight has Head office (with its locations) and a depot; Bolt
  // Electrical has a depot of its own; Van 3 is the workspace's own.
  // Kestrel Studios has no site yet, and Old client is archived.
  const sites = [
    site(1, 'Head office', { client_id: 7 }),
    site(4, 'Depot', { client_id: 7, city: 'Laverton North' }),
    site(5, 'Depot', { client_id: 8, city: 'Dandenong' }),
    site(2, 'Van 3', { address: null, city: null, has_pin: false, latitude: null, longitude: null }),
  ]
  const clients = [
    { id: 8, name: 'Bolt Electrical', code: 'BOLT' },
    { id: 7, name: 'Acme Freight', code: 'ACME' },
    { id: 9, name: 'Kestrel Studios' },
    { id: 10, name: 'Old client', archived_at: '2026-06-01T00:00:00Z' },
  ]
  const counts = countPlaces(LOCATIONS, [{ site_id: 1, location_id: 12 }, { site_id: 4, location_id: null }], [], new Set())
  const rows = (options: Partial<Parameters<typeof siteTreeRows>[4]> = {}) =>
    siteTreeRows(sites, LOCATIONS, counts, t, { expanded: new Set(), clients, ...options })

  it('puts each client above its sites, closed, and the workspace’s own under Our places', () => {
    expect(rows().map((r) => [r.id, r.level, r.name, r.sub, r.open])).toEqual([
      ['client:7', 0, 'Acme Freight', '2 places-count-sites · 2 places-count-assets', false],
      ['client:8', 0, 'Bolt Electrical', '1 places-count-sites', false],
      ['client:9', 0, 'Kestrel Studios', 'places-client-no-sites', undefined],
      ['own', 0, 'places-our-places', '1 places-count-sites', false],
    ])
  })

  it('opens a client onto its sites, and a site onto its locations, a level deeper', () => {
    const open = rows({ expanded: new Set(['client:7', 'site:1']) })
    expect(open.map((r) => [r.level, r.name])).toEqual([
      [0, 'Acme Freight'],
      [1, 'Depot'],
      [1, 'Head office'],
      [2, 'Level 1'],
      [2, 'Level 2'],
      [0, 'Bolt Electrical'],
      [0, 'Kestrel Studios'],
      [0, 'places-our-places'],
    ])
  })

  it('finds a site under its client, and a client by name with all its sites', () => {
    expect(rows({ query: 'dande' }).map((r) => r.name)).toEqual(['Bolt Electrical', 'Depot'])
    expect(rows({ query: 'acme' }).map((r) => [r.level, r.name])).toEqual([
      [0, 'Acme Freight'],
      [1, 'Depot'],
      [1, 'Head office'],
    ])
    expect(rows({ query: 'studio b' }).map((r) => r.name)).toEqual(['Acme Freight', 'Head office', 'Level 1', 'Studio B'])
  })

  it('tells two clients’ depots apart by the level they sit under', () => {
    const open = rows({ expanded: new Set(['client:7', 'client:8']) })
    const depots = open.filter((r) => r.name === 'Depot').map((r) => r.sub)
    expect(depots).toEqual(['Laverton North · 1 places-count-assets', 'Dandenong'])
  })

  it('draws no group for an archived client with no site, nor Our places with none', () => {
    const own = siteTreeRows(sites.slice(0, 3), LOCATIONS, counts, t, { expanded: new Set(), clients })
    expect(own.map((r) => r.id)).not.toContain('own')
    expect(own.map((r) => r.id)).not.toContain('client:10')
  })

  it('is the flat tree it always was with no client', () => {
    const flat = siteTreeRows(sites, LOCATIONS, counts, t, { expanded: new Set(), clients: [] })
    expect(flat.map((r) => [r.level, r.name])).toEqual([
      [0, 'Depot'],
      [0, 'Depot'],
      [0, 'Head office'],
      [0, 'Van 3'],
    ])
  })

  it('reads a client’s key, and Our places as a group rather than a place', () => {
    expect(parseKey(clientKey(7))).toEqual({ kind: 'client', id: 7 })
    expect(parseKey(OWN_KEY)).toBeNull()
  })

  it('counts a group’s sites and what is at them', () => {
    expect(groupCountsText([1, 4], counts, t)).toBe('2 places-count-sites · 2 places-count-assets')
    expect(groupCountsText([], counts, t)).toBe('places-client-no-sites')
  })
})

describe('jobs', () => {
  const job = (ticketId: number, day: string | null, time: string | null = null): JobView => ({
    ticketId,
    number: ticketId,
    title: `Job ${ticketId}`,
    day,
    time,
    siteId: null,
    locationId: null,
    where: 'Windsor',
  })

  it('group by plan day in order, each day by time, with empty days left out', () => {
    const groups = groupJobs(
      [job(1, null), job(2, '2026-12-02', '13:00'), job(3, '2026-12-02', '09:30'), job(4, '2026-12-09'), job(5, '2026-11-30')],
      '2026-12-02',
    )
    expect(groups.map((g) => [g.day, g.jobs.map((j) => j.ticketId)])).toEqual([
      ['earlier', [5]],
      ['today', [3, 2]],
      ['later', [4]],
      ['none', [1]],
    ])
  })

  it('are found by title, number or place', () => {
    expect(groupJobs([job(1, null), job(22, null)], '2026-12-02', '#22')[0].jobs.map((j) => j.ticketId)).toEqual([22])
    expect(groupJobs([job(1, null)], '2026-12-02', 'windsor')).toHaveLength(1)
  })
})

describe('arranging locations', () => {
  it('swaps a location with its sibling', () => {
    expect(arrangeLocation(LOCATIONS, 14, 'up')).toEqual([
      { id: 14, sort_order: 0 },
      { id: 10, sort_order: 1 },
    ])
    expect(arrangeLocation(LOCATIONS, 10, 'up')).toEqual([])
  })

  it('moves a location in under the one above, after what is already there', () => {
    expect(arrangeLocation(LOCATIONS, 14, 'in')).toEqual([{ id: 14, parent_id: 10, sort_order: 2 }])
    expect(arrangeLocation(LOCATIONS, 10, 'in')).toEqual([])
  })

  it('moves a location out beside its parent', () => {
    const moves = arrangeLocation(LOCATIONS, 12, 'out')
    expect(moves).toContainEqual({ id: 12, parent_id: null, sort_order: 1 })
    expect(moves).toContainEqual({ id: 14, sort_order: 2 })
    expect(arrangeLocation(LOCATIONS, 10, 'out')).toEqual([])
  })
})

describe('outlines', () => {
  it('indent two spaces a level and drop blank names', () => {
    expect(outlineText([{ name: 'Level 1', depth: 0 }, { name: ' Reception ', depth: 1 }, { name: ' ', depth: 0 }])).toBe(
      'Level 1\n  Reception',
    )
  })

  it('from the catalogue never nest under a name that is not being made', () => {
    const picks = [
      { key: 'block-a', name: 'Block A', depth: 0, ticked: false },
      { key: 'room-1', name: 'Room 1', depth: 1, ticked: true },
      { key: 'library', name: 'Library', depth: 0, ticked: true },
    ]
    expect(pickedOutline(picks)).toEqual([
      { name: 'Room 1', depth: 0 },
      { name: 'Library', depth: 0 },
    ])
    picks[0].ticked = true
    expect(pickedOutline(picks)[1]).toEqual({ name: 'Room 1', depth: 1 })
  })
})
