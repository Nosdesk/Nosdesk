/**
 * Attribution checks (location 1.2, P21).
 *
 * Every map surface draws its map through <LocationMap>, and that credit
 * always links to the credits page (LocationMap.spec, "links the credit on
 * ... to the credits page"). This holds the first half: nothing outside
 * `components/location/` builds a tile URL or drives the map engine, so a new
 * surface can't draw a map without the credit. It also holds the credits
 * page to the same wording as the map's corner, and the address packs'
 * notices to the catalogue the server reads them from, so a new pack can't
 * ship without its notice.
 */
import { describe, expect, it } from 'vitest'
import { isNosdeskTileHost, noticeParts, tileHost } from '../mapCredits'

const sources = import.meta.glob(
  ['../../../**/*.{vue,ts}', '../../../../../packages/core/src/**/*.{vue,ts}', '!**/*.spec.ts', '!**/__tests__/**'],
  { query: '?raw', import: 'default', eager: true },
) as Record<string, string>

const backend = import.meta.glob(
  ['../../../../../backend/src/services/location/packs.rs', '../../../../../backend/src/services/location/notices/*.NOTICE.txt'],
  { query: '?raw', import: 'default', eager: true },
) as Record<string, string>

/** A glob key (relative to this file) as a path from the frontend's `src/`,
 *  or from the repository for `packages/`. */
const HERE = 'file:///repo/frontend/src/components/location/__tests__/'
const short = (path: string) =>
  new URL(path, HERE).pathname.replace(/^\/repo\/frontend\/src\//, '').replace(/^\/repo\//, '')

/** The files that draw maps: the component, its engine and the tile maths. */
const MAP_DRAWERS = new Set([
  'components/location/LocationMap.vue',
  'components/location/mapEngine.ts',
  'packages/core/src/utils/mapTiles.ts',
])

describe('every map is a LocationMap', () => {
  const files = Object.entries(sources).map(([path, text]) => [short(path), text] as const)
  const file = (name: string) => files.find(([p]) => p === name)![1]

  it('finds the sources to check', () => {
    const names = files.map(([p]) => p)
    for (const drawer of MAP_DRAWERS) expect(names).toContain(drawer)
    expect(names).toContain('views/PlaceCreditsView.vue')
  })

  it('builds tile URLs and drives the map engine only inside the map component', () => {
    const outside = files
      .filter(([path]) => !MAP_DRAWERS.has(path))
      .filter(([, text]) => /\btileUrl\s*\(|\bnew\s+MapEngine\b/.test(text))
      .map(([path]) => path)
    expect(outside, `draws a map without LocationMap's credit: ${outside.join(', ')}`).toEqual([])
  })

  it('renders the real component wherever a map is shown', () => {
    const surfaces = files.filter(
      ([path, text]) => path.endsWith('.vue') && path !== 'components/location/LocationMap.vue' && /<LocationMap\b/.test(text),
    )
    // Today's surfaces, so a scan that silently stopped matching fails here.
    const names = surfaces.map(([path]) => path)
    for (const known of [
      'components/ticketComponents/TicketPlaceCard.vue',
      'components/settings/UserAddressesCard.vue',
      'views/PlacesView.vue',
      'views/PlaceView.vue',
    ]) {
      expect(names).toContain(known)
    }
    for (const [path, text] of surfaces) {
      expect(text, path).toMatch(/import\s+LocationMap\s+from\s+['"](@\/components\/location|\.)\/LocationMap\.vue['"]/)
    }
  })

  it('reads the credit wording from one place', () => {
    const map = file('components/location/LocationMap.vue')
    const page = file('views/PlaceCreditsView.vue')
    for (const text of [map, page]) {
      expect(text).toMatch(/from\s+['"](@\/components\/location|\.)\/mapCredits['"]/)
      expect(text).not.toContain("'OpenStreetMap contributors'")
    }
  })
})

describe('every pack Nosdesk builds ships with its notice', () => {
  const catalogue = Object.entries(backend).find(([p]) => p.endsWith('packs.rs'))![1]
  const notices = Object.entries(backend)
    .filter(([p]) => p.endsWith('.NOTICE.txt'))
    .map(([p, text]) => ({ file: p.split('/').pop()!.replace(/\.NOTICE\.txt$/, ''), text }))

  it('has a notice in the catalogue for every pack it lists, and lists every notice', () => {
    const listed = [...catalogue.matchAll(/file:\s*"([^"]+\.pack)"/g)].map((m) => m[1]).sort()
    const included = [...catalogue.matchAll(/include_str!\("notices\/([^"]+)\.NOTICE\.txt"\)/g)].map((m) => m[1]).sort()
    expect(listed.length).toBeGreaterThan(0)
    expect(included).toEqual(listed)
    expect(notices.map((n) => n.file).sort()).toEqual(listed)
    for (const n of notices) expect(n.text.trim(), n.file).not.toBe('')
  })

  it('never lists a pack whose sources nobody has cleared', () => {
    expect(catalogue).not.toMatch(/file:\s*"[^"]*UNREVIEWED/i)
  })
})

describe('mapCredits', () => {
  it("links a notice's web addresses and nothing else", () => {
    const parts = noticeParts(
      'G-NAF © Geoscape Australia.\nhttps://data.gov.au/data/dataset/g-naf\nSee https://creativecommons.org/licenses/by/4.0/. <b>Not markup</b>',
    )
    expect(parts.filter((p) => p.href).map((p) => p.href)).toEqual([
      'https://data.gov.au/data/dataset/g-naf',
      'https://creativecommons.org/licenses/by/4.0/',
    ])
    expect(parts.map((p) => p.text).join('')).toBe(
      'G-NAF © Geoscape Australia.\nhttps://data.gov.au/data/dataset/g-naf\nSee https://creativecommons.org/licenses/by/4.0/. <b>Not markup</b>',
    )
    expect(noticeParts('No links here.')).toEqual([{ text: 'No links here.' }])
  })

  it("knows Nosdesk's own tile host, which its privacy policy covers", () => {
    expect(isNosdeskTileHost('https://maps.nosdesk.com')).toBe(true)
    expect(isNosdeskTileHost('https://maps.nosdesk.com/')).toBe(true)
    expect(isNosdeskTileHost('https://tiles.example.com')).toBe(false)
    expect(isNosdeskTileHost('https://maps.nosdesk.com.example.com')).toBe(false)
    expect(isNosdeskTileHost(null)).toBe(false)
    expect(tileHost('https://tiles.example.com:8443/nosdesk')).toBe('tiles.example.com:8443')
  })
})
