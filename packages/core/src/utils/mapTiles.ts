/**
 * Web Mercator maths and tile addressing for the location map.
 *
 * Headless: positions are numbers and URLs are strings, so web and mobile
 * share one copy and the specs run without a browser. The component that
 * draws the map lives in the frontend (`components/location/LocationMap.vue`),
 * since this package may not touch the DOM.
 *
 * World coordinates run from 0 to 1 on both axes: x from the antimeridian
 * eastwards, y from the top of the Mercator square southwards. A zoom level
 * `z` draws that square `256 * 2^z` pixels wide.
 */

/** A tile's width and height in CSS pixels. */
export const TILE_SIZE = 256

/** The deepest zoom the tile host draws. The map overzooms past it. */
export const MAX_DATA_ZOOM = 15

/** Mercator stops here; anything further north or south is off the map. */
export const MAX_LATITUDE = 85.0511287798066

/** The tile host's landcover layer, credited to ESA WorldCover, is drawn at
 *  this zoom and below (Protomaps basemap, Daylight landcover). */
export const LANDCOVER_MAX_ZOOM = 7

export interface LatLon {
  lat: number
  lon: number
}

/** A point in world units, 0 to 1 on each axis. */
export interface WorldPoint {
  x: number
  y: number
}

export function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value))
}

/** The map's width in pixels at `zoom` (fractional zooms allowed). */
export function worldSize(zoom: number): number {
  return TILE_SIZE * 2 ** zoom
}

export function project(point: LatLon): WorldPoint {
  const lat = clamp(point.lat, -MAX_LATITUDE, MAX_LATITUDE)
  const r = (lat * Math.PI) / 180
  return {
    x: (point.lon + 180) / 360,
    y: (1 - Math.log(Math.tan(r) + 1 / Math.cos(r)) / Math.PI) / 2,
  }
}

export function unproject(point: WorldPoint): LatLon {
  const n = Math.PI - 2 * Math.PI * point.y
  return {
    lat: (180 / Math.PI) * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n))),
    lon: point.x * 360 - 180,
  }
}

/** The point's position in pixels from the map's top-left corner at `zoom`. */
export function toPixel(point: LatLon, zoom: number): { x: number; y: number } {
  const w = project(point)
  const size = worldSize(zoom)
  return { x: w.x * size, y: w.y * size }
}

/** The tile at integer zoom `z` that holds the point. */
export function tileAt(point: LatLon, z: number): { x: number; y: number } {
  const n = 2 ** z
  const w = project(point)
  return {
    x: clamp(Math.floor(w.x * n), 0, n - 1),
    y: clamp(Math.floor(w.y * n), 0, n - 1),
  }
}

/** The tiles of one data zoom that cover a view, inclusive on both ends. */
export interface TileRange {
  z: number
  x0: number
  x1: number
  y0: number
  y1: number
}

/**
 * The tiles at data zoom `z` that a `width` by `height` view needs, centred
 * on `center` and drawn at view zoom `zoom` (the data level is scaled by
 * `2^(zoom - z)`). Nothing outside the view is included, and the range is
 * clamped to the world, so a view past the edge asks for fewer tiles. An
 * empty view returns `null`.
 */
export function visibleTiles(
  center: WorldPoint,
  zoom: number,
  z: number,
  width: number,
  height: number,
): TileRange | null {
  if (width <= 0 || height <= 0) return null
  const n = 2 ** z
  const scale = 2 ** (zoom - z)
  const cx = center.x * n * TILE_SIZE
  const cy = center.y * n * TILE_SIZE
  const hw = width / 2 / scale
  const hh = height / 2 / scale
  // A tile that only touches the view's edge isn't in it.
  const edge = 1e-6
  const range = {
    z,
    x0: Math.max(0, Math.floor((cx - hw) / TILE_SIZE)),
    x1: Math.min(n - 1, Math.floor((cx + hw - edge) / TILE_SIZE)),
    y0: Math.max(0, Math.floor((cy - hh) / TILE_SIZE)),
    y1: Math.min(n - 1, Math.floor((cy + hh - edge) / TILE_SIZE)),
  }
  return range.x0 > range.x1 || range.y0 > range.y1 ? null : range
}

/** The tiles of a range, nearest the middle first, so the centre loads first. */
export function tilesOf(range: TileRange): Array<{ x: number; y: number }> {
  const mx = (range.x0 + range.x1) / 2
  const my = (range.y0 + range.y1) / 2
  const out: Array<{ x: number; y: number; d: number }> = []
  for (let y = range.y0; y <= range.y1; y++) {
    for (let x = range.x0; x <= range.x1; x++) out.push({ x, y, d: (x - mx) ** 2 + (y - my) ** 2 })
  }
  out.sort((a, b) => a.d - b.d)
  return out.map(({ x, y }) => ({ x, y }))
}

/** The integer zoom a gesture settles on. */
export function snapZoom(zoom: number, min: number, max: number): number {
  return clamp(Math.round(zoom), Math.ceil(min), Math.floor(max))
}

/** The data level drawn for a view zoom: the nearest one the host has. */
export function dataZoomFor(zoom: number, maxDataZoom = MAX_DATA_ZOOM): number {
  return clamp(Math.round(zoom), 0, maxDataZoom)
}

export interface FitOptions {
  /** Space kept clear on every side, in pixels. */
  padding?: number
  minZoom?: number
  maxZoom?: number
  /** The zoom for a single point, or several in the same place. */
  singleZoom?: number
}

/**
 * The centre and integer zoom that show every point inside a `width` by
 * `height` view with `padding` to spare. The zoom is rounded down so the
 * points fit at rest, after the snap to an integer. `null` with no points.
 */
export function fitBounds(
  points: LatLon[],
  width: number,
  height: number,
  options: FitOptions = {},
): { center: LatLon; zoom: number } | null {
  if (!points.length) return null
  const { padding = 32, minZoom = 2, maxZoom = 18, singleZoom = 16 } = options
  let x0 = Infinity
  let y0 = Infinity
  let x1 = -Infinity
  let y1 = -Infinity
  for (const p of points) {
    const w = project(p)
    x0 = Math.min(x0, w.x)
    x1 = Math.max(x1, w.x)
    y0 = Math.min(y0, w.y)
    y1 = Math.max(y1, w.y)
  }
  const center = unproject({ x: (x0 + x1) / 2, y: (y0 + y1) / 2 })
  const dx = (x1 - x0) * TILE_SIZE
  const dy = (y1 - y0) * TILE_SIZE
  if (dx === 0 && dy === 0) return { center, zoom: clamp(singleZoom, minZoom, maxZoom) }
  // A view smaller than its padding still fits the points, without the margin.
  const room = (size: number) => (size > padding * 2 + 1 ? size - padding * 2 : size)
  const fits = Math.min(
    dx > 0 ? room(width) / dx : Infinity,
    dy > 0 ? room(height) / dy : Infinity,
  )
  const zoom = Math.floor(Math.log2(fits))
  return { center, zoom: clamp(zoom, minZoom, Math.min(maxZoom, singleZoom)) }
}

// ---- Tile URLs -------------------------------------------------------------

/**
 * Where tiles come from.
 *
 * - `versioned` is the production service (`maps.nosdesk.com`):
 *   `{base}/{version}/{palette}/{z}/{x}/{y}.{kind}.svg`, where the version
 *   names a planet archive and the palette is `light`, `dark` or twelve hex
 *   colours.
 * - `spike` is the test Worker (`maps-spike.nosdesk.dev`):
 *   `{base}/{light|dark}/{z}/{x}/{y}.{kind}.svg`, with no custom palettes.
 */
export type TileSource =
  | { scheme: 'versioned'; base: string; version: string }
  | { scheme: 'spike'; base: string }

/** The production service's shape, which names a planet archive. */
export type VersionedTileSource = Extract<TileSource, { scheme: 'versioned' }>

/** The planet archive this build reads, named in the tile service's
 *  `ARCHIVES` (nosdesk-com `apps/maps/wrangler.toml`). */
export const DEFAULT_ARCHIVE_VERSION = '20261103'

/** The production tile service and the planet archive this build reads. */
export const DEFAULT_TILE_SOURCE: TileSource = {
  scheme: 'versioned',
  base: 'https://maps.nosdesk.com',
  version: DEFAULT_ARCHIVE_VERSION,
}

/** The tile service's own rule for an archive version. */
const ARCHIVE_VERSION = /^[0-9a-z]{1,16}$/

/**
 * A production-shape source from the server's settings (`tile_base`, and
 * `tile_archive_version` when it sends one). A version the service would
 * refuse falls back to this build's, so a bad setting can't empty the map.
 */
export function versionedTileSource(base: string, version?: string | null): VersionedTileSource {
  return { scheme: 'versioned', base, version: version && ARCHIVE_VERSION.test(version) ? version : DEFAULT_ARCHIVE_VERSION }
}

/** The same source reading another archive. Only a versioned source has
 *  one, and a version the service would refuse is ignored. */
export function withArchiveVersion(source: TileSource, version?: string | null): TileSource {
  if (source.scheme !== 'versioned' || !version || !ARCHIVE_VERSION.test(version)) return source
  return { ...source, version }
}

/** The public test Worker, for development. Rate limited per address. */
export const SPIKE_TILE_SOURCE: TileSource = {
  scheme: 'spike',
  base: 'https://maps-spike.nosdesk.dev',
}

export type TileKind = 'base' | 'lbl'

/** A palette as the tile host reads it: a named theme, or twelve colours of
 *  six lowercase hex digits run together (land, water, park, building, road,
 *  casing, major, motorway, rail, text, place, halo). */
export type PaletteText = string

const HEX_PALETTE = /^[0-9a-f]{72}$/

export function isPaletteText(text: string): boolean {
  return text === 'light' || text === 'dark' || HEX_PALETTE.test(text)
}

/** Twelve `#rrggbb` colours as palette text, or `null` if any isn't one. */
export function paletteFromColours(colours: readonly string[]): PaletteText | null {
  if (colours.length !== 12) return null
  const parts = colours.map((c) => c.trim().toLowerCase())
  if (!parts.every((c) => /^#[0-9a-f]{6}$/.test(c))) return null
  return parts.map((c) => c.slice(1)).join('')
}

/** Whether the source draws palettes other than light and dark. */
export function supportsCustomPalettes(source: TileSource): boolean {
  return source.scheme === 'versioned'
}

/** The palette the source will actually draw: the one asked for, or `light`
 *  or `dark` by `dark` when the source can't draw it. */
export function resolvePalette(source: TileSource, palette: PaletteText, dark: boolean): PaletteText {
  if (palette === 'light' || palette === 'dark') return palette
  return supportsCustomPalettes(source) && HEX_PALETTE.test(palette) ? palette : dark ? 'dark' : 'light'
}

/** The land colour of the tile host's named palettes (woopwoop-tiles `Theme`). */
export const NAMED_LAND: Readonly<Record<'light' | 'dark', string>> = { light: '#f4f1ea', dark: '#0e0f11' }

/** A palette's land colour as `#rrggbb`: what the map shows before tiles
 *  arrive, and instead of them when the host can't be reached. */
export function landColour(palette: PaletteText): string {
  if (palette === 'light' || palette === 'dark') return NAMED_LAND[palette]
  return HEX_PALETTE.test(palette) ? `#${palette.slice(0, 6)}` : NAMED_LAND.light
}

/**
 * One tile's URL. A palette the source can't draw falls back to `light` or
 * `dark` by `dark`, so the URL is always one the host serves.
 */
export function tileUrl(
  source: TileSource,
  palette: PaletteText,
  dark: boolean,
  z: number,
  x: number,
  y: number,
  kind: TileKind,
): string {
  const base = source.base.replace(/\/+$/, '')
  const p = resolvePalette(source, palette, dark)
  // Integers in their one spelling: one tile, one cache entry.
  const n = (v: number) => String(Math.trunc(v))
  const path = `${n(z)}/${n(x)}/${n(y)}.${kind}.svg`
  return source.scheme === 'versioned' ? `${base}/${source.version}/${p}/${path}` : `${base}/${p}/${path}`
}

// ---- Precision -------------------------------------------------------------

/** How close a geocoded point is to the address: WoopWoop's `Precision`. */
export type GeocodePrecision = 'house' | 'street' | 'locality'

export interface PlaceQuality {
  /** `null` when the geocoder said nothing about it. */
  precision: GeocodePrecision | null
  /** False when the match sits in a different suburb or postcode from the
   *  one asked for. `null` or absent when not known. */
  placeConfirmed?: boolean | null
  /** The dataset a point came from, or `manual` for a pin someone placed. */
  source?: string | null
}

/** Why a point reads as approximate, or `null` when it's exact. */
export type ApproximateReason = 'place' | 'street' | 'locality' | 'unknown'

/**
 * A point is exact only when it's a confirmed house match, or a person put
 * the pin there by hand. Anything else, including a point with no precision
 * at all, reads as approximate: a wrong pin that looks exact is the failure
 * to avoid.
 */
export function approximateReason(q: PlaceQuality): ApproximateReason | null {
  if (q.source === 'manual') return null
  if (q.placeConfirmed === false) return 'place'
  if (q.precision === 'house') return null
  if (q.precision === 'street' || q.precision === 'locality') return q.precision
  return 'unknown'
}

export function isApproximate(q: PlaceQuality): boolean {
  return approximateReason(q) !== null
}

/**
 * How a pin is drawn, one mark per meaning: a solid pin for an exact point,
 * a hollow pin for a street match or an unconfirmed one, and a shaded
 * circle with no pin for a town, since a pin would claim a spot it can't.
 */
export type MarkerKind = 'solid' | 'hollow' | 'area'

export function markerKind(q: PlaceQuality): MarkerKind {
  const r = approximateReason(q)
  return r === null ? 'solid' : r === 'locality' ? 'area' : 'hollow'
}

/** The zoom a single point opens at: closer for a house than for a town.
 *  Never more than one level past the tile host's data, where labels are
 *  already drawn at twice their size. */
export function zoomForPrecision(q: PlaceQuality): number {
  switch (approximateReason(q)) {
    case null:
      return MAX_DATA_ZOOM + 1
    case 'street':
      return MAX_DATA_ZOOM
    case 'locality':
      return 13
    default:
      return 14
  }
}

/** Past this many levels beyond the data, label tiles are drawn so large
 *  that they hide the map, so the map leaves them out. */
export const LABEL_OVERZOOM_LIMIT = 1.5

// ---- Open in Maps ----------------------------------------------------------

export type MapsProvider = 'apple' | 'google'

/**
 * A link that opens a place in Apple Maps or Google Maps. An exact point
 * goes as coordinates. An approximate one goes as its address text, so the
 * maps app does its own lookup instead of inheriting a coarse pin; with no
 * text, the coordinates are all there is.
 */
export function openInMapsUrl(
  point: LatLon,
  label: string,
  provider: MapsProvider,
  approximate = false,
): string {
  const text = label.trim()
  const ll = `${point.lat.toFixed(6)},${point.lon.toFixed(6)}`
  if (approximate && text) {
    return provider === 'apple'
      ? `https://maps.apple.com/?q=${encodeURIComponent(text)}`
      : `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(text)}`
  }
  if (provider === 'apple') return `https://maps.apple.com/?ll=${ll}${text ? `&q=${encodeURIComponent(text)}` : ''}`
  return `https://www.google.com/maps/search/?api=1&query=${ll}`
}

// ---- Clusters --------------------------------------------------------------

export interface ClusterInput extends LatLon {
  id: string
}

export interface Cluster {
  /** Member ids, in input order. */
  ids: string[]
  /** The members' middle, where the cluster's mark sits. */
  center: LatLon
}

/**
 * Groups points that would sit within `radius` pixels of each other at
 * integer zoom `zoom`. Greedy and in input order, so the same points give
 * the same groups every time; a group holds the points within `radius` of
 * its first member. A point on its own is a group of one.
 */
export function clusterPoints(points: ClusterInput[], zoom: number, radius: number): Cluster[] {
  const size = worldSize(zoom)
  const at = points.map((p) => {
    const w = project(p)
    return { p, x: w.x * size, y: w.y * size }
  })
  const grid = new Map<string, number[]>()
  const cell = (x: number, y: number) => `${Math.floor(x / radius)},${Math.floor(y / radius)}`
  at.forEach((a, i) => {
    const k = cell(a.x, a.y)
    const list = grid.get(k)
    if (list) list.push(i)
    else grid.set(k, [i])
  })
  const taken = new Array<boolean>(at.length).fill(false)
  const out: Cluster[] = []
  at.forEach((seed, i) => {
    if (taken[i]) return
    taken[i] = true
    const members = [i]
    const cx = Math.floor(seed.x / radius)
    const cy = Math.floor(seed.y / radius)
    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        for (const j of grid.get(`${cx + dx},${cy + dy}`) ?? []) {
          if (taken[j]) continue
          if (Math.hypot(at[j].x - seed.x, at[j].y - seed.y) <= radius) {
            taken[j] = true
            members.push(j)
          }
        }
      }
    }
    members.sort((a, b) => a - b)
    const mx = members.reduce((t, j) => t + at[j].x, 0) / members.length
    const my = members.reduce((t, j) => t + at[j].y, 0) / members.length
    out.push({ ids: members.map((j) => at[j].p.id), center: unproject({ x: mx / size, y: my / size }) })
  })
  return out
}

// ---- Fanning numbered marks apart -------------------------------------------

/** A numbered mark. A pin's number sits in its head, above its point; a
 *  town circle's sits at its centre. */
export interface FanInput extends LatLon {
  id: string
  shape: 'pin' | 'area'
}

/** Where a mark's number sits from its point, and half its size, in pixels. */
const FAN_CORE: Record<FanInput['shape'], { dy: number; hx: number; hy: number }> = {
  pin: { dy: -22, hx: 15, hy: 19 },
  area: { dy: 0, hx: 11, hy: 10 },
}

const FAN_PASSES = 8

/**
 * Pixel offsets that part numbered marks which would cover each other's
 * number at integer zoom `zoom`. Numbered marks never cluster, so where two
 * overlap they move apart along the line between them, just far enough, and
 * the map draws a leader back to each true point. Marks at the same
 * coordinates (two jobs at one address) never part with zoom, so they sit
 * side by side in input order. A mark with room has no entry.
 */
export function fanOut(points: FanInput[], zoom: number): Map<string, { x: number; y: number }> {
  const size = worldSize(zoom)
  const marks = points.map((p) => {
    const w = project(p)
    const core = FAN_CORE[p.shape]
    return { id: p.id, key: `${p.lat},${p.lon}`, x: w.x * size, y: w.y * size + core.dy, core, ox: 0, oy: 0 }
  })
  // Same coordinates: a row in input order, centred on the point.
  const same = new Map<string, typeof marks>()
  for (const m of marks) {
    const row = same.get(m.key)
    if (row) row.push(m)
    else same.set(m.key, [m])
  }
  for (const row of same.values()) {
    if (row.length < 2) continue
    let run = 0
    const at = row.map((m, i) => (run += i ? row[i - 1].core.hx + m.core.hx + 2 : 0))
    row.forEach((m, i) => (m.ox = at[i] - run / 2))
  }
  // Then push apart any pair still covering each other, a few passes over.
  for (let pass = 0; pass < FAN_PASSES; pass++) {
    let moved = false
    for (let i = 0; i < marks.length; i++) {
      for (let j = i + 1; j < marks.length; j++) {
        const a = marks[i]
        const b = marks[j]
        const sx = a.core.hx + b.core.hx + 2
        const sy = a.core.hy + b.core.hy + 2
        const dx = b.x + b.ox - (a.x + a.ox)
        const dy = b.y + b.oy - (a.y + a.oy)
        if (Math.abs(dx) >= sx || Math.abs(dy) >= sy) continue
        const nx = dx / sx
        const ny = dy / sy
        const d = Math.hypot(nx, ny)
        if (d >= 1) continue
        const [ux, uy] = d > 1e-6 ? [nx / d, ny / d] : [1, 0]
        const push = (1 - d) / 2
        a.ox -= ux * push * sx
        a.oy -= uy * push * sy
        b.ox += ux * push * sx
        b.oy += uy * push * sy
        moved = true
      }
    }
    if (!moved) break
  }
  const out = new Map<string, { x: number; y: number }>()
  for (const m of marks) {
    const x = Math.round(m.ox)
    const y = Math.round(m.oy)
    if (x || y) out.set(m.id, { x, y })
  }
  return out
}
