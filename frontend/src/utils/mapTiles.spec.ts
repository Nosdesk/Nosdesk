import { describe, expect, it } from 'vitest'
import {
  DEFAULT_ARCHIVE_VERSION,
  DEFAULT_TILE_SOURCE,
  MAX_DATA_ZOOM,
  NAMED_LAND,
  SPIKE_TILE_SOURCE,
  TILE_SIZE,
  approximateReason,
  clusterPoints,
  fanOut,
  dataZoomFor,
  fitBounds,
  isApproximate,
  isPaletteText,
  landColour,
  markerKind,
  openInMapsUrl,
  paletteFromColours,
  project,
  resolvePalette,
  snapZoom,
  tileAt,
  tileUrl,
  tilesOf,
  toPixel,
  unproject,
  versionedTileSource,
  visibleTiles,
  withArchiveVersion,
  worldSize,
  zoomForPrecision,
  type GeocodePrecision,
  type LatLon,
} from '@nosdesk/core/utils/mapTiles'

const MELBOURNE: LatLon = { lat: -37.8136, lon: 144.9631 }

describe('projection', () => {
  it('puts the origin in the middle of the world and the edges at 0 and 1', () => {
    expect(project({ lat: 0, lon: 0 })).toEqual({ x: 0.5, y: 0.5 })
    expect(project({ lat: 0, lon: -180 }).x).toBe(0)
    expect(project({ lat: 0, lon: 180 }).x).toBe(1)
    expect(project({ lat: 85.0511287798066, lon: 0 }).y).toBeCloseTo(0, 9)
    expect(project({ lat: -85.0511287798066, lon: 0 }).y).toBeCloseTo(1, 9)
  })

  it('clamps the poles to the Mercator square', () => {
    expect(project({ lat: 90, lon: 0 }).y).toBeCloseTo(0, 9)
    expect(project({ lat: -90, lon: 0 }).y).toBeCloseTo(1, 9)
  })

  it('round-trips a point', () => {
    const back = unproject(project(MELBOURNE))
    expect(back.lat).toBeCloseTo(MELBOURNE.lat, 9)
    expect(back.lon).toBeCloseTo(MELBOURNE.lon, 9)
  })

  it('gives pixels at a zoom and the tile that holds a point', () => {
    expect(worldSize(0)).toBe(TILE_SIZE)
    expect(toPixel({ lat: 0, lon: 0 }, 0)).toEqual({ x: 128, y: 128 })
    expect(toPixel({ lat: 0, lon: 0 }, 2)).toEqual({ x: 512, y: 512 })
    // OpenStreetMap's tile for Melbourne's CBD at z14.
    expect(tileAt(MELBOURNE, 14)).toEqual({ x: 14789, y: 10053 })
    expect(tileAt({ lat: 0, lon: 180 }, 3)).toEqual({ x: 7, y: 4 })
  })
})

describe('visibleTiles', () => {
  it('asks for exactly the tiles a view covers', () => {
    // A 512 by 512 view centred on a tile corner at z2 covers four tiles.
    const r = visibleTiles({ x: 0.5, y: 0.5 }, 2, 2, 512, 512)
    expect(r).toEqual({ z: 2, x0: 1, x1: 2, y0: 1, y1: 2 })
    expect(tilesOf(r!)).toHaveLength(4)
  })

  it('leaves out a tile the view only touches', () => {
    // Centred on a tile's middle, 256 wide: one tile, not its neighbours.
    const r = visibleTiles({ x: 0.375, y: 0.375 }, 2, 2, 256, 256)
    expect(r).toEqual({ z: 2, x0: 1, x1: 1, y0: 1, y1: 1 })
  })

  it('needs fewer data tiles when a level is overzoomed', () => {
    const atLevel = visibleTiles(project(MELBOURNE), 15, 15, 800, 600)!
    const overzoomed = visibleTiles(project(MELBOURNE), 16, 15, 800, 600)!
    const count = (r: typeof atLevel) => (r.x1 - r.x0 + 1) * (r.y1 - r.y0 + 1)
    expect(count(overzoomed)).toBeLessThan(count(atLevel))
  })

  it('clamps to the world and returns nothing for an empty view', () => {
    const r = visibleTiles({ x: 0, y: 0 }, 1, 1, 1024, 1024)
    expect(r).toEqual({ z: 1, x0: 0, x1: 1, y0: 0, y1: 1 })
    expect(visibleTiles({ x: 0.5, y: 0.5 }, 3, 3, 0, 300)).toBeNull()
  })

  it('orders tiles from the middle out', () => {
    const order = tilesOf({ z: 4, x0: 0, x1: 2, y0: 0, y1: 2 })
    expect(order[0]).toEqual({ x: 1, y: 1 })
    expect(order).toHaveLength(9)
  })
})

describe('zoom', () => {
  it('snaps to the nearest integer inside the limits', () => {
    expect(snapZoom(3.4, 2, 18)).toBe(3)
    expect(snapZoom(3.5, 2, 18)).toBe(4)
    expect(snapZoom(0.7, 2, 18)).toBe(2)
    expect(snapZoom(19.2, 2, 18)).toBe(18)
  })

  it('draws the nearest data level the host has', () => {
    expect(dataZoomFor(12.4)).toBe(12)
    expect(dataZoomFor(17.6)).toBe(MAX_DATA_ZOOM)
    expect(dataZoomFor(-1)).toBe(0)
  })

  it('opens a single point closer for a house than for a town', () => {
    const house = zoomForPrecision({ precision: 'house', placeConfirmed: true })
    const street = zoomForPrecision({ precision: 'street' })
    const town = zoomForPrecision({ precision: 'locality' })
    expect(house).toBeGreaterThan(street)
    expect(street).toBeGreaterThan(town)
    expect(house).toBeLessThanOrEqual(MAX_DATA_ZOOM + 1)
  })
})

describe('fitBounds', () => {
  const sydney: LatLon = { lat: -33.8688, lon: 151.2093 }

  it('returns nothing with no points', () => {
    expect(fitBounds([], 800, 600)).toBeNull()
  })

  it('uses the single zoom for one point, or several in the same place', () => {
    const one = fitBounds([MELBOURNE], 800, 600, { singleZoom: 16 })!
    expect(one.zoom).toBe(16)
    expect(one.center.lat).toBeCloseTo(MELBOURNE.lat, 9)
    expect(one.center.lon).toBeCloseTo(MELBOURNE.lon, 9)
    const same = fitBounds([MELBOURNE, { ...MELBOURNE }], 800, 600, { singleZoom: 15 })!
    expect(same.zoom).toBe(15)
  })

  it('picks the closest integer zoom that still fits every point with padding', () => {
    const f = fitBounds([MELBOURNE, sydney], 800, 600, { padding: 32 })!
    const span = (z: number) => {
      const a = toPixel(MELBOURNE, z)
      const b = toPixel(sydney, z)
      return { w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) }
    }
    const at = span(f.zoom)
    expect(at.w).toBeLessThanOrEqual(800 - 64)
    expect(at.h).toBeLessThanOrEqual(600 - 64)
    const closer = span(f.zoom + 1)
    expect(closer.w > 800 - 64 || closer.h > 600 - 64).toBe(true)
    expect(Number.isInteger(f.zoom)).toBe(true)
  })

  it('centres between the points and keeps within the zoom limits', () => {
    const f = fitBounds([{ lat: 10, lon: -10 }, { lat: -10, lon: 10 }], 400, 400, { minZoom: 2, maxZoom: 18 })!
    expect(f.center.lat).toBeCloseTo(0, 6)
    expect(f.center.lon).toBeCloseTo(0, 6)
    const world = fitBounds([{ lat: 80, lon: -170 }, { lat: -80, lon: 170 }], 200, 200, { minZoom: 2 })!
    expect(world.zoom).toBe(2)
  })
})

describe('tile URLs', () => {
  // The production Worker's route (nosdesk-com apps/maps/src/route.ts).
  const PATH =
    /^\/([0-9a-z]{1,16})\/([a-z0-9]{4,72})\/(0|[1-9]\d?)\/(0|[1-9]\d{0,5})\/(0|[1-9]\d{0,5})\.(base|lbl)\.svg$/
  const hex = paletteFromColours(Array.from({ length: 12 }, (_, i) => `#0${i.toString(16)}a0b0`))!

  it('builds the production shape the Worker accepts', () => {
    const url = tileUrl(DEFAULT_TILE_SOURCE, 'dark', true, 14, 14789, 10053, 'base')
    expect(url).toBe('https://maps.nosdesk.com/20261103/dark/14/14789/10053.base.svg')
    expect(PATH.test(new URL(url).pathname)).toBe(true)
    const custom = new URL(tileUrl(DEFAULT_TILE_SOURCE, hex, false, 0, 0, 0, 'lbl')).pathname
    expect(PATH.test(custom)).toBe(true)
    expect(custom).toContain(`/${hex}/`)
  })

  it('builds the test Worker shape, which only knows light and dark', () => {
    expect(tileUrl(SPIKE_TILE_SOURCE, 'light', false, 3, 7, 4, 'lbl')).toBe('https://maps-spike.nosdesk.dev/light/3/7/4.lbl.svg')
    expect(tileUrl(SPIKE_TILE_SOURCE, hex, true, 3, 7, 4, 'base')).toBe('https://maps-spike.nosdesk.dev/dark/3/7/4.base.svg')
  })

  it('spells each tile one way, and trims a trailing slash from the base', () => {
    const src = { scheme: 'spike' as const, base: 'https://tiles.example.com/' }
    expect(tileUrl(src, 'light', false, 5.0, 3, 2, 'base')).toBe('https://tiles.example.com/light/5/3/2.base.svg')
  })

  it('accepts only twelve lowercase six-digit colours as a palette', () => {
    expect(hex).toHaveLength(72)
    expect(isPaletteText(hex)).toBe(true)
    expect(isPaletteText('light')).toBe(true)
    expect(isPaletteText(hex.toUpperCase())).toBe(false)
    expect(paletteFromColours(['#fff'])).toBeNull()
    expect(paletteFromColours(Array(12).fill('red'))).toBeNull()
    expect(paletteFromColours(Array(12).fill('#ABCDEF'))).toBe('abcdef'.repeat(12))
  })

  it('builds a source from the server settings, keeping this build\'s archive when the version is missing or bad', () => {
    expect(versionedTileSource('https://tiles.example.com', '20270101')).toEqual({
      scheme: 'versioned',
      base: 'https://tiles.example.com',
      version: '20270101',
    })
    expect(versionedTileSource('https://tiles.example.com').version).toBe(DEFAULT_ARCHIVE_VERSION)
    expect(versionedTileSource('https://tiles.example.com', '../x').version).toBe(DEFAULT_ARCHIVE_VERSION)
    expect(withArchiveVersion(DEFAULT_TILE_SOURCE, '20270101')).toMatchObject({ version: '20270101' })
    expect(withArchiveVersion(DEFAULT_TILE_SOURCE, 'Not Valid')).toBe(DEFAULT_TILE_SOURCE)
    expect(withArchiveVersion(SPIKE_TILE_SOURCE, '20270101')).toBe(SPIKE_TILE_SOURCE)
  })

  it('resolves the palette a source can draw, and its land colour', () => {
    expect(resolvePalette(DEFAULT_TILE_SOURCE, hex, true)).toBe(hex)
    expect(resolvePalette(SPIKE_TILE_SOURCE, hex, true)).toBe('dark')
    expect(resolvePalette(DEFAULT_TILE_SOURCE, 'not-a-palette', false)).toBe('light')
    expect(landColour('dark')).toBe(NAMED_LAND.dark)
    expect(landColour(hex)).toBe(`#${hex.slice(0, 6)}`)
  })
})

describe('approximate', () => {
  const cases: Array<[GeocodePrecision | null, boolean | null | undefined, string | null, string | null, string]> = [
    // precision, placeConfirmed, source, reason, marker
    ['house', true, 'gnaf', null, 'solid'],
    ['house', null, null, null, 'solid'],
    ['house', undefined, null, null, 'solid'],
    ['house', false, 'gnaf', 'place', 'hollow'],
    ['street', true, null, 'street', 'hollow'],
    ['street', false, null, 'place', 'hollow'],
    ['locality', true, null, 'locality', 'area'],
    ['locality', null, null, 'locality', 'area'],
    [null, null, null, 'unknown', 'hollow'],
    [null, null, 'manual', null, 'solid'],
    ['street', false, 'manual', null, 'solid'],
  ]

  it.each(cases)('%s, confirmed %s, source %s reads as %s', (precision, placeConfirmed, source, reason, marker) => {
    const q = { precision, placeConfirmed, source }
    expect(approximateReason(q)).toBe(reason)
    expect(isApproximate(q)).toBe(reason !== null)
    expect(markerKind(q)).toBe(marker)
  })
})

describe('openInMapsUrl', () => {
  it('sends an exact point as coordinates', () => {
    expect(openInMapsUrl(MELBOURNE, '2 Swanston St', 'google')).toBe(
      'https://www.google.com/maps/search/?api=1&query=-37.813600,144.963100',
    )
    expect(openInMapsUrl(MELBOURNE, '2 Swanston St', 'apple')).toBe(
      'https://maps.apple.com/?ll=-37.813600,144.963100&q=2%20Swanston%20St',
    )
  })

  it('sends an approximate one as its address text, so the maps app looks it up', () => {
    expect(openInMapsUrl(MELBOURNE, 'High St, Windsor', 'google', true)).toBe(
      'https://www.google.com/maps/search/?api=1&query=High%20St%2C%20Windsor',
    )
    expect(openInMapsUrl(MELBOURNE, 'High St, Windsor', 'apple', true)).toBe('https://maps.apple.com/?q=High%20St%2C%20Windsor')
    // With no text, the coordinates are all there is.
    expect(openInMapsUrl(MELBOURNE, ' ', 'google', true)).toContain('query=-37.813600,144.963100')
  })
})

describe('clusterPoints', () => {
  const near = [
    { id: 'a', lat: -37.8146, lon: 144.9703 },
    { id: 'b', lat: -37.8141, lon: 144.9712 },
    { id: 'c', lat: -37.8158, lon: 144.9697 },
  ]
  const far = { id: 'd', lat: -37.8357, lon: 144.7975 }

  it('groups points that would overlap at a zoom, and splits them closer in', () => {
    const out = clusterPoints([...near, far], 11, 36)
    expect(out.map((c) => c.ids)).toEqual([['a', 'b', 'c'], ['d']])
    const closer = clusterPoints([...near, far], 17, 36)
    expect(closer.every((c) => c.ids.length === 1)).toBe(true)
  })

  it('puts a group at its members’ middle, and gives the same groups every time', () => {
    const [group] = clusterPoints(near, 11, 36)
    expect(group.center.lat).toBeLessThan(-37.8141)
    expect(group.center.lat).toBeGreaterThan(-37.8158)
    expect(clusterPoints(near, 11, 36)).toEqual(clusterPoints(near, 11, 36))
  })

  it('keeps every point exactly once', () => {
    const many = Array.from({ length: 200 }, (_, i) => ({ id: String(i), lat: -37.8 + (i % 20) * 0.003, lon: 144.9 + Math.floor(i / 20) * 0.003 }))
    const ids = clusterPoints(many, 13, 36).flatMap((c) => c.ids)
    expect(ids).toHaveLength(200)
    expect(new Set(ids).size).toBe(200)
  })
})

describe('fanOut', () => {
  /** A pin's number box (head) at zoom `z`, after its offset. */
  const head = (p: LatLon, o: { x: number; y: number } | undefined, z: number) => {
    const at = toPixel(p, z)
    return { x: at.x + (o?.x ?? 0), y: at.y - 22 + (o?.y ?? 0) }
  }
  const clear = (a: { x: number; y: number }, b: { x: number; y: number }) => Math.abs(a.x - b.x) >= 30 || Math.abs(a.y - b.y) >= 38

  it('moves two overlapping pins apart along the line between them, just far enough', () => {
    const a = { id: 'a', lat: -37.8183, lon: 144.9969, shape: 'pin' as const }
    const b = { id: 'b', lat: -37.8172, lon: 144.9985, shape: 'pin' as const }
    const z = 13
    const out = fanOut([a, b], z)
    const oa = out.get('a')!
    const ob = out.get('b')!
    // b is up and to the right of a, so b moves that way and a the other.
    expect(ob.x).toBeGreaterThan(0)
    expect(ob.y).toBeLessThan(0)
    expect(oa.x).toBeLessThan(0)
    expect(oa.y).toBeGreaterThan(0)
    const ha = head(a, oa, z)
    const hb = head(b, ob, z)
    // Parted to the edge of overlapping, give or take the rounding to whole pixels.
    expect(Math.hypot((hb.x - ha.x) / 32, (hb.y - ha.y) / 40)).toBeGreaterThan(0.93)
    expect(Math.hypot(oa.x, oa.y)).toBeLessThan(20)
  })

  it('leaves pins with room alone', () => {
    const out = fanOut(
      [
        { id: 'a', lat: -37.8183, lon: 144.9969, shape: 'pin' },
        { id: 'b', lat: -37.8506, lon: 144.9927, shape: 'pin' },
      ],
      14,
    )
    expect(out.size).toBe(0)
  })

  it('sets jobs at one address side by side in order, at every zoom', () => {
    const spot = { lat: -37.8559, lon: 144.9925 }
    for (const z of [10, 14, 18]) {
      const out = fanOut(
        [
          { id: 'one', ...spot, shape: 'pin' },
          { id: 'two', ...spot, shape: 'pin' },
          { id: 'three', ...spot, shape: 'pin' },
        ],
        z,
      )
      const xs = ['one', 'two', 'three'].map((id) => out.get(id)?.x ?? 0)
      expect(xs[0]).toBeLessThan(xs[1])
      expect(xs[1]).toBeLessThan(xs[2])
      expect(xs[0] + xs[2]).toBe(0)
      expect(xs[1] - xs[0]).toBeGreaterThanOrEqual(30)
      expect(['one', 'two', 'three'].every((id) => (out.get(id)?.y ?? 0) === 0)).toBe(true)
    }
  })

  it('parts a crowd so no two numbers overlap', () => {
    const crowd = Array.from({ length: 6 }, (_, i) => ({
      id: String(i),
      lat: -37.8183 + (i % 3) * 0.0004,
      lon: 144.9969 + Math.floor(i / 3) * 0.0005,
      shape: 'pin' as const,
    }))
    const z = 13
    const out = fanOut(crowd, z)
    const heads = crowd.map((p) => head(p, out.get(p.id), z))
    for (let i = 0; i < heads.length; i++) {
      for (let j = i + 1; j < heads.length; j++) expect(clear(heads[i], heads[j]) || Math.hypot((heads[i].x - heads[j].x) / 32, (heads[i].y - heads[j].y) / 40) > 0.9).toBe(true)
    }
  })

  it('keeps a town circle\'s number clear of a pin at the same place', () => {
    const spot = { lat: -37.8676, lon: 144.9809 }
    const out = fanOut(
      [
        { id: 'town', ...spot, shape: 'area' },
        { id: 'pin', ...spot, shape: 'pin' },
      ],
      12,
    )
    expect(out.size).toBe(2)
    expect((out.get('town')?.x ?? 0) < (out.get('pin')?.x ?? 0)).toBe(true)
  })

  it('gives the same offsets every time', () => {
    const pts = [
      { id: 'a', lat: -37.8183, lon: 144.9969, shape: 'pin' as const },
      { id: 'b', lat: -37.8172, lon: 144.9985, shape: 'pin' as const },
    ]
    expect(fanOut(pts, 12)).toEqual(fanOut(pts, 12))
  })
})
