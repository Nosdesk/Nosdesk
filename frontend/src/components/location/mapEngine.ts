/**
 * The moving part of <LocationMap>: tile layers, gestures and the frame loop.
 *
 * Ported from the gesture spike (`docs/plans/locations-worker-spike/src/page.html`)
 * and changed for a map that sits inside a page rather than filling it.
 *
 * - Each data zoom is one layer of 256px tiles, moved by a single CSS
 *   transform, so a gesture only touches the compositor. A new layer's tiles
 *   fade in over the old one, which stays until they have loaded.
 * - Gestures change the zoom continuously and settle on an integer zoom
 *   when released. At rest the layers drop `will-change`, so the browser
 *   redraws overzoomed SVG sharp at its final scale.
 * - Only tiles inside the view are requested. A tile that leaves the view
 *   before it loads is cancelled, so a fast pan doesn't queue a trail of
 *   requests.
 * - The frame loop runs only while something moves, and stops at rest.
 *
 * DOM writes happen in the frame loop and DOM reads happen at the start of
 * a gesture, never interleaved, so a frame causes no forced layout.
 */
import {
  TILE_SIZE,
  MAX_DATA_ZOOM,
  LABEL_OVERZOOM_LIMIT,
  clamp,
  dataZoomFor,
  project,
  snapZoom,
  tilesOf,
  unproject,
  visibleTiles,
  worldSize,
  type LatLon,
  type TileKind,
} from '@nosdesk/core/utils/mapTiles'

export type MapStatus = 'loading' | 'ready' | 'unavailable'

export interface MapView {
  center: LatLon
  zoom: number
}

export interface MapBounds {
  north: number
  south: number
  east: number
  west: number
}

export interface MapEngineOptions {
  /** Receives gestures and gives the map its size. */
  viewport: HTMLElement
  /** Holds the land, water and road layers. */
  baseStage: HTMLElement
  /** Holds the label layers, drawn above the base. */
  labelStage: HTMLElement
  tileUrl: (z: number, x: number, y: number, kind: TileKind) => string
  minZoom?: number
  maxZoom?: number
  maxDataZoom?: number
  /** Plain wheel scrolls the page; Ctrl or Cmd with the wheel, or a
   *  trackpad pinch, zooms the map. */
  cooperative?: boolean
  /** False for a static map: no gestures and no keys, so the page scrolls
   *  over it and a tap goes to whatever holds it. */
  interactive?: boolean
  reducedMotion?: boolean
  /** After every frame that moved the map. */
  onFrame?: () => void
  onStatus?: (status: MapStatus) => void
  /** When the map comes to rest after moving. */
  onRest?: (view: MapView) => void
  /** When the map starts moving (`true`) and comes to rest (`false`). */
  onMotion?: (moving: boolean) => void
  /** A plain wheel turned over a cooperative map. */
  onWheelPassed?: () => void
  /** A single tap or click that didn't move the map, after the double-tap
   *  window has passed. */
  onTap?: (target: EventTarget | null) => void
  /** How long the first tiles have to load before the host is checked. */
  firstLoadTimeoutMs?: number
  /** How long the host check waits. */
  probeTimeoutMs?: number
  /** After the host is found unreachable, the first quiet retry; each
   *  later one waits twice as long, up to five minutes. */
  retryMs?: number
  /** The first retry of a single tile that failed after the map loaded;
   *  each later one waits twice as long, up to a minute. */
  tileRetryMs?: number
  /** A one-finger touch that tried to move a cooperative map; the page
   *  scrolls instead, and two fingers move the map. */
  onTouchPassed?: () => void
  // Seams for tests.
  requestFrame?: (cb: (now: number) => void) => number
  cancelFrame?: (id: number) => void
  now?: () => number
  devicePixelRatio?: () => number
}

interface Tile {
  x: number
  y: number
  base: HTMLImageElement
  label: HTMLImageElement
  baseDone: boolean
  labelDone: boolean
  /** Failures so far, and the retry waiting, per kind. */
  fails: Record<TileKind, number>
  retry: Record<TileKind, ReturnType<typeof setTimeout> | null>
}

interface Level {
  z: number
  base: HTMLDivElement
  label: HTMLDivElement
  /** The tile at the layer's origin, so offsets stay small numbers. */
  ox: number
  oy: number
  tiles: Map<string, Tile>
  pending: number
}

type Anim =
  | { kind: 'zoom'; from: number; to: number; sx: number; sy: number; ax: number; ay: number; ms: number; t0: number }
  | { kind: 'pan'; fx: number; fy: number; tx: number; ty: number; ms: number; t0: number }

interface Pointer {
  x: number
  y: number
}

const TAP_SLOP = 8
const CAPTURE_SLOP = 4
const DOUBLE_TAP_MS = 300
/** Two taps further apart than this are two taps, not a double tap. */
const DOUBLE_TAP_SLOP = 32
/** While fingers are down, a new layer waits for the zoom to hold this long,
 *  so a pinch through a level costs nothing. */
const LEVEL_HOLD_MS = 140
const KEY_PAN = 96
/** Tries for one tile after its first failure. */
const TILE_RETRIES = 5

export class MapEngine {
  private readonly o: Required<
    Pick<
      MapEngineOptions,
      'minZoom' | 'maxZoom' | 'maxDataZoom' | 'firstLoadTimeoutMs' | 'probeTimeoutMs' | 'retryMs' | 'tileRetryMs'
    >
  > &
    MapEngineOptions

  private zf = 2
  private wx = 0.5
  private wy = 0.5
  private W = 0
  private H = 0

  private levels = new Map<number, Level>()
  private cur: number | null = null
  private since = 0
  private dirty = true
  private frameId = 0
  private anim: Anim | null = null
  private inertia: { vx: number; vy: number; t: number } | null = null
  private gesture = false
  private moving = false
  private destroyed = false
  private moved = false
  private labelsOff = false

  private pointers = new Map<number, Pointer>()
  private captured = new Set<number>()
  private pinch: { d0: number; z0: number; ax: number; ay: number; x: number; y: number } | null = null
  private travel = 0
  private vel: Array<[number, number, number]> = []
  private lastTap = 0
  private touchHinted = false
  private lastTapAt: Pointer = { x: 0, y: 0 }
  private tapTimer: ReturnType<typeof setTimeout> | null = null
  private downTarget: EventTarget | null = null
  private rect: { left: number; top: number } = { left: 0, top: 0 }
  private wheelEnd: ReturnType<typeof setTimeout> | null = null

  private state: MapStatus = 'loading'
  private everLoaded = false
  private baseRequested = 0
  private baseFailed = 0
  private firstLoadTimer: ReturnType<typeof setTimeout> | null = null
  private probe: HTMLImageElement | null = null
  private probeTimer: ReturnType<typeof setTimeout> | null = null
  private retryTimer: ReturnType<typeof setTimeout> | null = null
  private retryDelay = 0

  constructor(options: MapEngineOptions) {
    this.o = {
      minZoom: 2,
      maxZoom: 18,
      maxDataZoom: MAX_DATA_ZOOM,
      firstLoadTimeoutMs: 10_000,
      probeTimeoutMs: 8_000,
      retryMs: 15_000,
      tileRetryMs: 2_000,
      ...options,
    }
    if (this.o.interactive === false) return
    const v = this.o.viewport
    v.addEventListener('pointerdown', this.onPointerDown)
    v.addEventListener('pointermove', this.onPointerMove)
    v.addEventListener('pointerup', this.onPointerUp)
    v.addEventListener('pointercancel', this.onPointerUp)
    v.addEventListener('wheel', this.onWheel, { passive: false })
    v.addEventListener('touchmove', this.onTouchMove, { passive: false })
    v.addEventListener('keydown', this.onKeyDown)
  }

  // ---- Public ---------------------------------------------------------------

  /** The view's zoom, fractional while a gesture runs. */
  get zoom(): number {
    return this.zf
  }

  get status(): MapStatus {
    return this.state
  }

  get view(): MapView {
    return { center: unproject({ x: this.wx, y: this.wy }), zoom: this.zf }
  }

  get size(): { width: number; height: number } {
    return { width: this.W, height: this.H }
  }

  /** The data zoom being drawn, or `null` before the first frame. */
  get dataZoom(): number | null {
    return this.cur
  }

  /** True once a gesture or key has moved the map. */
  get userMoved(): boolean {
    return this.moved
  }

  get bounds(): MapBounds {
    const p = worldSize(this.zf)
    const nw = unproject({ x: this.wx - this.W / 2 / p, y: this.wy - this.H / 2 / p })
    const se = unproject({ x: this.wx + this.W / 2 / p, y: this.wy + this.H / 2 / p })
    return { north: nw.lat, south: se.lat, west: nw.lon, east: se.lon }
  }

  setSize(width: number, height: number): void {
    if (width === this.W && height === this.H) return
    this.W = Math.max(0, width)
    this.H = Math.max(0, height)
    this.invalidate()
  }

  /** Moves the view. `byUser` marks it as the person's own choice (opening
   *  a cluster, picking from a list), so a later resize keeps it. */
  setView(center: LatLon, zoom: number, animate = false, byUser = false): void {
    if (byUser) this.moved = true
    this.stopMotion()
    const w = project(center)
    const z = clamp(zoom, this.o.minZoom, this.o.maxZoom)
    if (animate && !this.o.reducedMotion && this.W > 0) {
      // Pan first at the current zoom, then settle the zoom about the centre.
      this.beginMove()
      if (Math.round(z) === Math.round(this.zf)) {
        this.anim = { kind: 'pan', fx: this.wx, fy: this.wy, tx: w.x, ty: w.y, ms: 320, t0: this.now() }
      } else {
        this.wx = w.x
        this.wy = w.y
        this.anim = { kind: 'zoom', from: this.zf, to: z, sx: this.W / 2, sy: this.H / 2, ax: w.x, ay: w.y, ms: 320, t0: this.now() }
      }
    } else {
      this.wx = w.x
      this.wy = w.y
      this.zf = z
    }
    this.invalidate()
  }

  zoomIn(): void {
    this.moved = true
    this.zoomTo(snapZoom(this.targetZoom(), this.o.minZoom, this.o.maxZoom) + 1, this.W / 2, this.H / 2)
  }

  zoomOut(): void {
    this.moved = true
    this.zoomTo(snapZoom(this.targetZoom(), this.o.minZoom, this.o.maxZoom) - 1, this.W / 2, this.H / 2)
  }

  /** Where a point sits in the view, in pixels from its top-left corner. */
  toScreen(point: LatLon): { x: number; y: number } {
    const w = project(point)
    const p = worldSize(this.zf)
    return { x: this.W / 2 + (w.x - this.wx) * p, y: this.H / 2 + (w.y - this.wy) * p }
  }

  /** The point under a position in the view. */
  toLatLon(x: number, y: number): LatLon {
    const p = worldSize(this.zf)
    return unproject({
      x: clamp(this.wx + (x - this.W / 2) / p, 0, 1),
      y: clamp(this.wy + (y - this.H / 2) / p, 0, 1),
    })
  }

  /** Whether a point is inside the view, at least `inset` pixels from its edge. */
  contains(point: LatLon, inset = 0): boolean {
    const s = this.toScreen(point)
    return s.x >= inset && s.y >= inset && s.x <= this.W - inset && s.y <= this.H - inset
  }

  /** Swap the tile URLs (a theme change). Drawn layers go; the view stays. */
  setTileUrl(tileUrl: MapEngineOptions['tileUrl']): void {
    this.o.tileUrl = tileUrl
    for (const l of [...this.levels.values()]) this.dropLevel(l)
    this.cur = null
    this.invalidate()
  }

  setCooperative(on: boolean): void {
    this.o.cooperative = on
  }

  /** Draw again on the next frame. Pins call this when they change. */
  invalidate(): void {
    this.dirty = true
    this.schedule()
  }

  /** Pan by a number of pixels, animated unless motion is reduced. */
  panBy(dx: number, dy: number): void {
    this.moved = true
    this.stopMotion()
    this.beginMove()
    const p = worldSize(this.zf)
    const tx = clamp(this.wx + dx / p, 0, 1)
    const ty = clamp(this.wy + dy / p, 0, 1)
    if (this.o.reducedMotion) {
      this.wx = tx
      this.wy = ty
    } else {
      this.anim = { kind: 'pan', fx: this.wx, fy: this.wy, tx, ty, ms: 180, t0: this.now() }
    }
    this.invalidate()
  }

  destroy(): void {
    this.destroyed = true
    const v = this.o.viewport
    v.removeEventListener('pointerdown', this.onPointerDown)
    v.removeEventListener('pointermove', this.onPointerMove)
    v.removeEventListener('pointerup', this.onPointerUp)
    v.removeEventListener('pointercancel', this.onPointerUp)
    v.removeEventListener('wheel', this.onWheel)
    v.removeEventListener('touchmove', this.onTouchMove)
    v.removeEventListener('keydown', this.onKeyDown)
    if (this.frameId) (this.o.cancelFrame ?? cancelAnimationFrame)(this.frameId)
    this.frameId = 0
    for (const t of [this.tapTimer, this.wheelEnd, this.firstLoadTimer, this.probeTimer, this.retryTimer]) if (t) clearTimeout(t)
    if (this.probe) this.cancelImage(this.probe)
    for (const l of [...this.levels.values()]) this.dropLevel(l)
  }

  // ---- Frame loop -----------------------------------------------------------

  private now(): number {
    return (this.o.now ?? (() => performance.now()))()
  }

  private schedule(): void {
    if (this.frameId || this.destroyed) return
    this.frameId = (this.o.requestFrame ?? requestAnimationFrame)((t) => this.frame(t))
  }

  private frame(now: number): void {
    this.frameId = 0
    if (this.destroyed) return
    if (this.anim) {
      const a = this.anim
      const t = a.ms > 0 ? clamp((now - a.t0) / a.ms, 0, 1) : 1
      const e = 1 - (1 - t) ** 3
      if (a.kind === 'zoom') this.zoomAround(a.from + (a.to - a.from) * e, a.sx, a.sy, a.ax, a.ay)
      else {
        this.wx = a.fx + (a.tx - a.fx) * e
        this.wy = a.fy + (a.ty - a.fy) * e
        this.dirty = true
      }
      if (t >= 1) this.anim = null
    } else if (this.inertia) {
      const i = this.inertia
      const dt = Math.min(now - i.t, 32)
      i.t = now
      const p = worldSize(this.zf)
      this.wx -= (i.vx * dt) / p
      this.wy -= (i.vy * dt) / p
      i.vx *= 0.94 ** (dt / 16)
      i.vy *= 0.94 ** (dt / 16)
      this.dirty = true
      if (Math.hypot(i.vx, i.vy) < 0.03) this.inertia = null
    }

    const still = !this.anim && !this.inertia && !this.gesture
    let rested = false
    if (still && this.moving) {
      this.rest()
      rested = true
    }

    const sized = this.W > 0 && this.H > 0
    if (sized && (this.dirty || this.gesture)) {
      const before = this.cur
      const changed = this.dirty
      this.dirty = false
      this.wx = clamp(this.wx, 0, 1)
      this.wy = clamp(this.wy, 0, 1)
      // Held fingers keep the loop running so a pinch can settle on a layer,
      // but a frame with nothing new writes nothing.
      this.pickLevel(now)
      const L = this.cur === null ? undefined : this.levels.get(this.cur)
      if (changed || before !== this.cur) {
        if (L) this.fill(L)
        for (const l of this.levels.values()) this.place(l)
        const off = this.zf > this.o.maxDataZoom + LABEL_OVERZOOM_LIMIT
        if (off !== this.labelsOff) {
          this.labelsOff = off
          this.o.labelStage.classList.toggle('nd-map-labels-off', off)
        }
        this.o.onFrame?.()
      }
      // Once the current layer is complete, the older ones can go.
      if (L && !L.pending && still) {
        for (const l of [...this.levels.values()]) if (l !== L) this.dropLevel(l)
      }
      if (this.levels.size > 3 && L) {
        const far = [...this.levels.values()]
          .filter((l) => l !== L)
          .sort((a, b) => Math.abs(b.z - L.z) - Math.abs(a.z - L.z))[0]
        if (far) this.dropLevel(far)
      }
    }

    if (rested) this.o.onRest?.(this.view)
    // A map with no size (a collapsed card) waits for one rather than spinning.
    const waiting = this.gesture || this.anim || this.inertia || (this.dirty && sized)
    if (waiting) this.schedule()
  }

  private targetZoom(): number {
    return this.anim?.kind === 'zoom' ? this.anim.to : this.zf
  }

  private pickLevel(now: number): void {
    const want = dataZoomFor(this.targetZoom(), this.o.maxDataZoom)
    if (want === this.cur) {
      this.since = 0
      return
    }
    if (this.gesture && this.cur !== null && Math.abs(this.zf - this.cur) < 1.3) {
      if (!this.since) {
        this.since = now
        return
      }
      if (now - this.since < LEVEL_HOLD_MS) return
    }
    this.since = 0
    const old = this.cur === null ? undefined : this.levels.get(this.cur)
    if (old) {
      old.label.classList.add('nd-map-out')
      // The old layer is a backdrop now; what it hasn't loaded, it won't need.
      for (const [k, t] of old.tiles) {
        if (!t.baseDone || !t.labelDone) this.removeTile(old, k, t)
      }
    }
    this.cur = want
    const L = this.levels.get(want)
    if (L) {
      L.label.classList.remove('nd-map-out')
      this.o.baseStage.appendChild(L.base)
      this.o.labelStage.appendChild(L.label)
    } else this.makeLevel(want)
  }

  private makeLevel(z: number): Level {
    const n = 2 ** z
    const base = document.createElement('div')
    const label = document.createElement('div')
    base.className = label.className = this.moving ? 'nd-map-level' : 'nd-map-level nd-map-rest'
    const L: Level = {
      z,
      base,
      label,
      ox: Math.floor(this.wx * n),
      oy: Math.floor(this.wy * n),
      tiles: new Map(),
      pending: 0,
    }
    this.o.baseStage.appendChild(base)
    this.o.labelStage.appendChild(label)
    this.levels.set(z, L)
    return L
  }

  private dropLevel(L: Level): void {
    for (const [k, t] of L.tiles) this.removeTile(L, k, t)
    L.base.remove()
    L.label.remove()
    this.levels.delete(L.z)
  }

  private fill(L: Level): void {
    if (this.state === 'unavailable') return
    // A zoom animation fills the level it is heading for, for the view it
    // ends on. Filled for the view it passes through, a far lower zoom would
    // span millions of that level's tiles (a world view that gains pins and
    // zooms to fit them), and the page would hang asking for them. Outside
    // an animation a level is never filled from more than two zooms out.
    const zoom = this.anim?.kind === 'zoom' ? this.anim.to : Math.max(this.zf, L.z - 2)
    const range = visibleTiles({ x: this.wx, y: this.wy }, zoom, L.z, this.W, this.H)
    if (!range) return
    for (const { x, y } of tilesOf(range)) {
      const k = `${x}/${y}`
      if (!L.tiles.has(k)) L.tiles.set(k, this.makeTile(L, x, y))
    }
    // A tile that left the view before loading is cancelled; a loaded one
    // is kept a little longer, so a pan back doesn't flash.
    for (const [k, t] of L.tiles) {
      const out = (m: number) => t.x < range.x0 - m || t.x > range.x1 + m || t.y < range.y0 - m || t.y > range.y1 + m
      if ((!t.baseDone || !t.labelDone) ? out(0) : out(1)) this.removeTile(L, k, t)
    }
  }

  private makeTile(L: Level, x: number, y: number): Tile {
    const t: Tile = {
      x,
      y,
      base: this.tileImage(L, x, y, 'base'),
      label: this.tileImage(L, x, y, 'lbl'),
      baseDone: false,
      labelDone: false,
      fails: { base: 0, lbl: 0 },
      retry: { base: null, lbl: null },
    }
    if (!this.firstLoadTimer && !this.everLoaded) {
      this.firstLoadTimer = setTimeout(() => {
        this.firstLoadTimer = null
        if (!this.everLoaded) this.checkHost()
      }, this.o.firstLoadTimeoutMs)
    }
    this.load(L, t, 'base')
    this.load(L, t, 'lbl')
    return t
  }

  private tileImage(L: Level, x: number, y: number, kind: TileKind): HTMLImageElement {
    const px = (x - L.ox) * TILE_SIZE
    const py = (y - L.oy) * TILE_SIZE
    // Labels are drawn twice the tile's size and centred on it, so a name
    // can run past the tile's edge without being cut.
    return kind === 'base'
      ? this.makeImage(px, py, TILE_SIZE)
      : this.makeImage(px - TILE_SIZE / 2, py - TILE_SIZE / 2, TILE_SIZE * 2)
  }

  /** Starts one image of a tile loading, and handles how it ends. */
  private load(L: Level, t: Tile, kind: TileKind): void {
    const img = kind === 'base' ? t.base : t.label
    const done = () => {
      if (kind === 'base') t.baseDone = true
      else t.labelDone = true
      L.pending--
    }
    L.pending++
    if (kind === 'base') {
      t.baseDone = false
      this.baseRequested++
    } else {
      t.labelDone = false
      img.setAttribute('fetchpriority', 'low')
    }
    img.onload = () => {
      done()
      img.classList.add('nd-map-on')
      if (kind === 'base') this.loaded()
      this.invalidate()
    }
    img.onerror = () => {
      done()
      img.remove()
      if (kind === 'base') this.baseError()
      this.scheduleTileRetry(L, t, kind)
      this.invalidate()
    }
    // Tiles are absolute URLs on the public tile host, not app files, so they
    // load as they are on web and in the mobile app (its CSP allows https images).
    // eslint-disable-next-line no-restricted-syntax
    img.src = this.o.tileUrl(L.z, t.x, t.y, kind)
    ;(kind === 'base' ? L.base : L.label).appendChild(img)
  }

  /** A tile that failed is asked for again while it stays in view, waiting
   *  twice as long each time. A tile the host doesn't have (open ocean at
   *  the deepest zoom) stops after a few tries, and the browser answers
   *  those from its cache anyway. */
  private scheduleTileRetry(L: Level, t: Tile, kind: TileKind): void {
    if (this.destroyed || t.fails[kind] >= TILE_RETRIES) return
    const delay = Math.min(this.o.tileRetryMs * 2 ** t.fails[kind], 60_000)
    t.fails[kind]++
    t.retry[kind] = setTimeout(() => {
      t.retry[kind] = null
      const key = `${t.x}/${t.y}`
      // While the host is down, recovery starts the layers over instead.
      if (this.levels.get(L.z) !== L || L.tiles.get(key) !== t || this.state === 'unavailable') return
      const range = visibleTiles({ x: this.wx, y: this.wy }, this.zf, L.z, this.W, this.H)
      const inView = range && t.x >= range.x0 && t.x <= range.x1 && t.y >= range.y0 && t.y <= range.y1
      if (!inView) {
        // Out of view: forget it, so it's asked for afresh when it's back.
        this.removeTile(L, key, t)
        return
      }
      const img = this.tileImage(L, t.x, t.y, kind)
      if (kind === 'base') t.base = img
      else t.label = img
      this.load(L, t, kind)
    }, delay)
  }

  private makeImage(left: number, top: number, size: number): HTMLImageElement {
    const img = document.createElement('img')
    // Before `src`, so not even the first request carries the page's URL.
    img.setAttribute('referrerpolicy', 'no-referrer')
    img.alt = ''
    img.decoding = 'async'
    img.draggable = false
    img.className = 'nd-map-tile'
    img.style.cssText = `left:${left}px;top:${top}px;width:${size}px;height:${size}px`
    return img
  }

  private removeTile(L: Level, key: string, t: Tile): void {
    for (const k of ['base', 'lbl'] as const) {
      const r = t.retry[k]
      if (r) clearTimeout(r)
      t.retry[k] = null
    }
    if (!t.baseDone) L.pending--
    if (!t.labelDone) L.pending--
    this.cancelImage(t.base)
    this.cancelImage(t.label)
    L.tiles.delete(key)
  }

  /** Stops a load in flight: clearing `src` aborts the request. */
  private cancelImage(img: HTMLImageElement): void {
    img.onload = null
    img.onerror = null
    img.removeAttribute('src')
    img.remove()
  }

  private place(L: Level): void {
    const s = 2 ** (this.zf - L.z)
    let tx = this.W / 2 + (L.ox * TILE_SIZE - this.wx * worldSize(L.z)) * s
    let ty = this.H / 2 + (L.oy * TILE_SIZE - this.wy * worldSize(L.z)) * s
    if (!this.moving && s === 1) {
      // At rest on a whole zoom, land on device pixels so tile seams stay shut.
      const dpr = this.o.devicePixelRatio?.() ?? (typeof devicePixelRatio === 'number' ? devicePixelRatio : 1)
      tx = Math.round(tx * dpr) / dpr
      ty = Math.round(ty * dpr) / dpr
    }
    L.base.style.transform = L.label.style.transform = `translate3d(${tx}px,${ty}px,0) scale(${s})`
  }

  /** At rest the layers drop `will-change`, so the browser may redraw them at
   *  their final scale and overzoomed SVG stays sharp. */
  private rest(): void {
    this.moving = false
    for (const l of this.levels.values()) {
      l.base.classList.add('nd-map-rest')
      l.label.classList.add('nd-map-rest')
    }
    this.dirty = true
    this.o.onMotion?.(false)
  }

  private beginMove(): void {
    if (this.moving) return
    this.moving = true
    for (const l of this.levels.values()) {
      l.base.classList.remove('nd-map-rest')
      l.label.classList.remove('nd-map-rest')
    }
    this.o.onMotion?.(true)
  }

  private stopMotion(): void {
    this.anim = null
    this.inertia = null
  }

  private anchorAt(sx: number, sy: number): [number, number] {
    const p = worldSize(this.zf)
    return [this.wx + (sx - this.W / 2) / p, this.wy + (sy - this.H / 2) / p]
  }

  private zoomAround(z: number, sx: number, sy: number, ax: number, ay: number): void {
    this.zf = clamp(z, this.o.minZoom, this.o.maxZoom)
    const p = worldSize(this.zf)
    this.wx = ax - (sx - this.W / 2) / p
    this.wy = ay - (sy - this.H / 2) / p
    this.dirty = true
  }

  private zoomTo(to: number, sx: number, sy: number, ms = 260): void {
    this.beginMove()
    this.inertia = null
    const [ax, ay] = this.anchorAt(sx, sy)
    const target = clamp(to, this.o.minZoom, this.o.maxZoom)
    this.anim = {
      kind: 'zoom',
      from: this.zf,
      to: target,
      sx,
      sy,
      ax,
      ay,
      ms: this.o.reducedMotion ? 0 : ms,
      t0: this.now(),
    }
    this.invalidate()
  }

  // ---- Tile host health -----------------------------------------------------

  private setStatus(s: MapStatus): void {
    if (s === this.state) return
    this.state = s
    this.o.onStatus?.(s)
  }

  private loaded(): void {
    if (this.everLoaded) return
    this.everLoaded = true
    if (this.firstLoadTimer) clearTimeout(this.firstLoadTimer)
    if (this.retryTimer) clearTimeout(this.retryTimer)
    this.firstLoadTimer = this.retryTimer = null
    this.retryDelay = 0
    if (this.state === 'unavailable') {
      // The host is back. Tiles that failed are marked done and would never
      // be asked for again, so the layers start over.
      for (const l of [...this.levels.values()]) this.dropLevel(l)
      this.cur = null
      this.baseFailed = 0
    }
    this.setStatus('ready')
    this.invalidate()
  }

  /** Check the host again now (the browser came back online). */
  retry(): void {
    if (this.state !== 'unavailable' || this.probe) return
    if (this.retryTimer) clearTimeout(this.retryTimer)
    this.retryTimer = null
    this.checkHost()
  }

  private scheduleRetry(): void {
    if (this.retryTimer || this.destroyed) return
    this.retryDelay = this.retryDelay ? Math.min(this.retryDelay * 2, 300_000) : this.o.retryMs
    this.retryTimer = setTimeout(() => {
      this.retryTimer = null
      this.checkHost()
    }, this.retryDelay)
  }

  /** A missing tile and a dead host look the same to an `<img>`. Before any
   *  tile has loaded, enough failures send one request for the world tile,
   *  which always exists; after one has loaded, a failure is just a gap. */
  private baseError(): void {
    if (this.everLoaded) return
    this.baseFailed++
    if (this.baseFailed >= Math.min(4, this.baseRequested)) this.checkHost()
  }

  private checkHost(): void {
    if (this.probe || this.everLoaded || this.destroyed) return
    const img = this.makeImage(0, 0, 1)
    this.probe = img
    const done = () => {
      this.cancelImage(img)
      if (this.probeTimer) clearTimeout(this.probeTimer)
      this.probeTimer = null
      this.probe = null
    }
    const fail = () => {
      done()
      if (this.everLoaded) return
      this.setStatus('unavailable')
      this.scheduleRetry()
    }
    img.onload = () => {
      done()
      this.loaded()
    }
    img.onerror = fail
    this.probeTimer = setTimeout(fail, this.o.probeTimeoutMs)
    // A tile host URL, as above.
    // eslint-disable-next-line no-restricted-syntax
    img.src = this.o.tileUrl(0, 0, 0, 'base')
  }

  // ---- Input ----------------------------------------------------------------

  private readRect(): void {
    const r = this.o.viewport.getBoundingClientRect()
    this.rect = { left: r.left, top: r.top }
  }

  private local(e: { clientX: number; clientY: number }): Pointer {
    return { x: e.clientX - this.rect.left, y: e.clientY - this.rect.top }
  }

  private two(): { d: number; x: number; y: number } {
    const [a, b] = [...this.pointers.values()]
    return { d: Math.max(1, Math.hypot(a.x - b.x, a.y - b.y)), x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }
  }

  private capture(id: number): void {
    if (this.captured.has(id)) return
    try {
      this.o.viewport.setPointerCapture?.(id)
      this.captured.add(id)
    } catch {
      // The pointer is gone already; nothing to hold.
    }
  }

  private onPointerDown = (e: PointerEvent): void => {
    if (e.pointerType === 'mouse' && e.button !== 0) return
    if (!this.pointers.size) {
      this.readRect()
      this.downTarget = e.target
    }
    this.pointers.set(e.pointerId, this.local(e))
    if (this.pointers.size === 1) this.touchHinted = false
    this.travel = 0
    this.vel = []
    this.stopMotion()
    this.gesture = true
    this.beginMove()
    if (this.pointers.size === 2) {
      const p = this.two()
      const [ax, ay] = this.anchorAt(p.x, p.y)
      this.pinch = { d0: p.d, z0: this.zf, ax, ay, x: p.x, y: p.y }
      for (const id of this.pointers.keys()) this.capture(id)
    }
    this.schedule()
  }

  private onPointerMove = (e: PointerEvent): void => {
    const p = this.pointers.get(e.pointerId)
    if (!p) return
    const q = this.local(e)
    const dx = q.x - p.x
    const dy = q.y - p.y
    p.x = q.x
    p.y = q.y
    this.travel += Math.abs(dx) + Math.abs(dy)
    // On a cooperative map one finger belongs to the page: the browser
    // scrolls (and cancels this pointer), and the map waits for two.
    if (e.pointerType === 'touch' && this.o.cooperative && this.pointers.size === 1 && !this.pinch) {
      if (this.travel > TAP_SLOP && !this.touchHinted) {
        this.touchHinted = true
        this.o.onTouchPassed?.()
      }
      return
    }
    // Capture only once it's a drag, so a tap on a pin still reaches it.
    if (this.travel > CAPTURE_SLOP) this.capture(e.pointerId)
    if (this.pointers.size === 2 && this.pinch) {
      const t = this.two()
      this.pinch.x = t.x
      this.pinch.y = t.y
      this.zoomAround(this.pinch.z0 + Math.log2(t.d / this.pinch.d0), t.x, t.y, this.pinch.ax, this.pinch.ay)
      this.moved = true
    } else if (this.pointers.size === 1 && !this.pinch) {
      const s = worldSize(this.zf)
      this.wx -= dx / s
      this.wy -= dy / s
      this.dirty = true
      if (this.travel > TAP_SLOP) this.moved = true
      const t = this.now()
      this.vel.push([t, dx, dy])
      while (this.vel.length && t - this.vel[0][0] > 90) this.vel.shift()
    }
    this.schedule()
  }

  private onPointerUp = (e: PointerEvent): void => {
    if (!this.pointers.delete(e.pointerId)) return
    if (this.captured.delete(e.pointerId)) {
      try {
        this.o.viewport.releasePointerCapture?.(e.pointerId)
      } catch {
        // Already released.
      }
    }
    if (this.pinch) {
      if (this.pointers.size < 2) {
        const at = this.pinch
        this.pinch = null
        this.pointers.clear()
        this.gesture = false
        this.zoomTo(snapZoom(this.zf, this.o.minZoom, this.o.maxZoom), at.x, at.y, 240)
      }
      return
    }
    if (this.pointers.size) return
    this.gesture = false
    this.dirty = true
    if (this.travel < TAP_SLOP && e.type === 'pointerup') {
      const t = this.now()
      const at = this.local(e)
      const near = Math.hypot(at.x - this.lastTapAt.x, at.y - this.lastTapAt.y) < DOUBLE_TAP_SLOP
      if (t - this.lastTap < DOUBLE_TAP_MS && near) {
        if (this.tapTimer) clearTimeout(this.tapTimer)
        this.tapTimer = null
        this.lastTap = 0
        this.moved = true
        this.zoomTo(snapZoom(this.zf, this.o.minZoom, this.o.maxZoom) + 1, at.x, at.y)
      } else {
        this.lastTap = t
        this.lastTapAt = at
        const target = this.downTarget
        if (this.tapTimer) clearTimeout(this.tapTimer)
        this.tapTimer = setTimeout(() => {
          this.tapTimer = null
          this.o.onTap?.(target)
        }, DOUBLE_TAP_MS)
      }
      this.schedule()
      return
    }
    if (this.vel.length > 1) {
      const ms = Math.max(this.now() - this.vel[0][0], 16)
      const vx = this.vel.reduce((a, v) => a + v[1], 0) / ms
      const vy = this.vel.reduce((a, v) => a + v[2], 0) / ms
      if (Math.hypot(vx, vy) > 0.15 && !this.o.reducedMotion) this.inertia = { vx, vy, t: this.now() }
    }
    this.schedule()
  }

  /** Two fingers on a cooperative map move the map, not the page. One
   *  finger is left alone, so the page scrolls. */
  private onTouchMove = (e: TouchEvent): void => {
    if (this.o.cooperative && e.touches.length >= 2 && e.cancelable) e.preventDefault()
  }

  private onWheel = (e: WheelEvent): void => {
    if (this.o.cooperative && !e.ctrlKey && !e.metaKey) {
      this.o.onWheelPassed?.()
      return
    }
    e.preventDefault()
    if (!this.wheelEnd) this.readRect()
    this.moved = true
    this.beginMove()
    this.stopMotion()
    this.gesture = true
    const at = this.local(e)
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? this.H || 400 : 1
    const [ax, ay] = this.anchorAt(at.x, at.y)
    // A trackpad pinch arrives as a wheel with Ctrl held, in finer steps.
    this.zoomAround(this.zf - e.deltaY * unit * (e.ctrlKey ? 0.012 : 0.0028), at.x, at.y, ax, ay)
    if (this.wheelEnd) clearTimeout(this.wheelEnd)
    this.wheelEnd = setTimeout(() => {
      this.wheelEnd = null
      this.gesture = false
      this.zoomTo(snapZoom(this.zf, this.o.minZoom, this.o.maxZoom), at.x, at.y, 200)
    }, 160)
    this.schedule()
  }

  private onKeyDown = (e: KeyboardEvent): void => {
    if (e.target !== this.o.viewport || e.ctrlKey || e.metaKey || e.altKey) return
    const step = e.shiftKey ? KEY_PAN * 3 : KEY_PAN
    switch (e.key) {
      case 'ArrowLeft':
        this.panBy(-step, 0)
        break
      case 'ArrowRight':
        this.panBy(step, 0)
        break
      case 'ArrowUp':
        this.panBy(0, -step)
        break
      case 'ArrowDown':
        this.panBy(0, step)
        break
      case '+':
      case '=':
        this.zoomIn()
        break
      case '-':
      case '_':
        this.zoomOut()
        break
      default:
        return
    }
    e.preventDefault()
  }
}
