/**
 * The engine on a hand-driven clock: frames run when the spec says, and
 * tiles load or fail when the spec fires their events, since jsdom loads no
 * images. Each spec asserts tiles exist before asserting anything about
 * them, so an empty map can't pass. Gestures that need layout (pointer
 * drags, pinch) are measured in a real browser instead.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { MapEngine, type MapEngineOptions, type MapStatus } from '../mapEngine'
import { TILE_SIZE, unproject, visibleTiles, project, type LatLon } from '@nosdesk/core/utils/mapTiles'

let queue: Array<(t: number) => void> = []
let now = 0
let created: HTMLImageElement[] = []
/** Each image's first URL, kept after a cancel clears it. */
let firstSrc = new Map<HTMLImageElement, string>()
/** The referrer policy each image had when its `src` was set. */
let policyAtSrc: Array<string | null> = []

function flush(frames = 1): void {
  for (let i = 0; i < frames; i++) {
    now += 16
    const q = queue
    queue = []
    q.forEach((cb) => cb(now))
  }
}

/** The middle of a z14 tile, so a 512 by 512 view holds 3 by 3 tiles with
 *  no edge on a tile boundary. */
const CENTRE: LatLon = unproject({ x: 14789.5 / 2 ** 14, y: 10053.5 / 2 ** 14 })
const ELSEWHERE: LatLon = { lat: 51.5074, lon: -0.1278 }

function setup(options: Partial<MapEngineOptions> = {}) {
  const viewport = document.createElement('div')
  const baseStage = document.createElement('div')
  const labelStage = document.createElement('div')
  viewport.append(baseStage, labelStage)
  document.body.append(viewport)
  const statuses: MapStatus[] = []
  const e = new MapEngine({
    viewport,
    baseStage,
    labelStage,
    tileUrl: (z, x, y, kind) => `https://tiles.test/${z}/${x}/${y}.${kind}.svg`,
    requestFrame: (cb) => queue.push(cb),
    cancelFrame: () => {},
    now: () => now,
    devicePixelRatio: () => 1,
    onStatus: (s) => statuses.push(s),
    ...options,
  })
  const tiles = () => [...viewport.querySelectorAll<HTMLImageElement>('img.nd-map-tile')]
  const base = () => tiles().filter((i) => i.getAttribute('src')?.endsWith('.base.svg'))
  const probes = () => created.filter((i) => firstSrc.get(i)?.endsWith('/0/0/0.base.svg'))
  return { e, viewport, baseStage, labelStage, statuses, tiles, base, probes }
}

const fire = (img: HTMLImageElement, type: 'load' | 'error') => img.dispatchEvent(new Event(type))

beforeEach(() => {
  queue = []
  now = 0
  created = []
  firstSrc = new Map()
  policyAtSrc = []
  const make = Document.prototype.createElement
  const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src')!
  vi.spyOn(document, 'createElement').mockImplementation(function (this: Document, tag: string, opts?: ElementCreationOptions) {
    const el = make.call(document, tag, opts)
    if (el instanceof HTMLImageElement) {
      created.push(el)
      Object.defineProperty(el, 'src', {
        configurable: true,
        get: () => src.get!.call(el),
        set: (v: string) => {
          policyAtSrc.push(el.getAttribute('referrerpolicy'))
          if (!firstSrc.has(el)) firstSrc.set(el, v)
          src.set!.call(el, v)
        },
      })
    }
    return el
  } as typeof document.createElement)
})

afterEach(() => {
  vi.restoreAllMocks()
  vi.useRealTimers()
  document.body.innerHTML = ''
})

describe('MapEngine tiles', () => {
  it('requests exactly the tiles in view, each with no referrer before its src is set', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const range = visibleTiles(project(CENTRE), 14, 14, 512, 512)!
    expect(range).toMatchObject({ x0: 14788, x1: 14790, y0: 10052, y1: 10054 })
    expect(m.base()).toHaveLength(9)
    expect(m.tiles()).toHaveLength(18)
    expect(policyAtSrc.length).toBeGreaterThanOrEqual(18)
    expect(policyAtSrc.every((p) => p === 'no-referrer')).toBe(true)
    for (const img of m.tiles()) expect(img.getAttribute('referrerpolicy')).toBe('no-referrer')
    const urls = m.base().map((i) => i.getAttribute('src'))
    expect(urls).toContain('https://tiles.test/14/14789/10053.base.svg')
  })

  it('asks only for the tiles of the view a long zoom ends on', () => {
    // A world view that gains pins zooms to fit them. The level it heads
    // for is filled for where it lands, not for the world it starts from.
    const { e, base } = setup({ minZoom: 2 })
    e.setSize(512, 512)
    e.setView({ lat: 20, lon: 0 }, 2)
    flush()
    e.setView(CENTRE, 14, true)
    flush()
    const z14 = base().filter((i) => i.getAttribute('src')!.includes('/14/'))
    expect(z14.length).toBeGreaterThan(0)
    expect(z14.length).toBeLessThanOrEqual(16)
  })

  it('requests nothing while it has no size', () => {
    const m = setup()
    m.e.setView(CENTRE, 14)
    flush(3)
    expect(m.tiles()).toHaveLength(0)
    expect(queue).toHaveLength(0)
  })

  it('cancels tiles that leave the view before they load', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const first = m.tiles()
    expect(first.length).toBeGreaterThan(0)
    m.e.setView(ELSEWHERE, 14)
    flush()
    for (const img of first) {
      expect(img.isConnected).toBe(false)
      expect(img.hasAttribute('src')).toBe(false)
    }
    const there = visibleTiles(project(ELSEWHERE), 14, 14, 512, 512)!
    expect(m.tiles()).toHaveLength((there.x1 - there.x0 + 1) * (there.y1 - there.y0 + 1) * 2)
  })

  it('fades a tile in when it loads', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const [img] = m.base()
    expect(img.classList.contains('nd-map-on')).toBe(false)
    fire(img, 'load')
    expect(img.classList.contains('nd-map-on')).toBe(true)
    expect(m.statuses).toEqual(['ready'])
  })

  it('hides labels past one and a half levels of overzoom', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 16)
    flush()
    expect(m.labelStage.classList.contains('nd-map-labels-off')).toBe(false)
    m.e.setView(CENTRE, 17)
    flush()
    expect(m.labelStage.classList.contains('nd-map-labels-off')).toBe(true)
  })

  it('takes every tile away on destroy', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const all = m.tiles()
    expect(all.length).toBeGreaterThan(0)
    m.e.destroy()
    expect(m.tiles()).toHaveLength(0)
    expect(all.every((i) => !i.hasAttribute('src'))).toBe(true)
  })
})

describe('MapEngine when the tile host fails', () => {
  it('checks the host after the first tiles fail, and says so only when that fails too', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const base = m.base()
    expect(base).toHaveLength(9)
    base.slice(0, 3).forEach((i) => fire(i, 'error'))
    expect(m.probes()).toHaveLength(0)
    base.slice(3).forEach((i) => fire(i, 'error'))
    expect(m.probes()).toHaveLength(1)
    const [probe] = m.probes()
    expect(probe).toBeDefined()
    expect(probe.getAttribute('referrerpolicy')).toBe('no-referrer')
    expect(m.statuses).toEqual([])
    fire(probe, 'error')
    expect(m.statuses).toEqual(['unavailable'])
  })

  it('reads missing tiles over a live host as gaps, not a failure', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    m.base().forEach((i) => fire(i, 'error'))
    fire(m.probes()[0], 'load')
    expect(m.statuses).toEqual(['ready'])
  })

  it('treats a failure after the first load as a gap', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const [first, ...rest] = m.base()
    fire(first, 'load')
    rest.forEach((i) => fire(i, 'error'))
    expect(m.probes()).toHaveLength(0)
    expect(m.statuses).toEqual(['ready'])
  })

  it('checks the host when the first tiles take too long', () => {
    vi.useFakeTimers()
    const m = setup({ firstLoadTimeoutMs: 10_000 })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    expect(m.probes()).toHaveLength(0)
    vi.advanceTimersByTime(10_000)
    expect(m.probes()).toHaveLength(1)
    vi.advanceTimersByTime(8_000)
    expect(m.statuses).toEqual(['unavailable'])
  })

  it('retries quietly, and starts the tiles over when the host is back', () => {
    vi.useFakeTimers()
    const m = setup({ retryMs: 15_000 })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    m.base().forEach((i) => fire(i, 'error'))
    fire(m.probes()[0], 'error')
    expect(m.statuses).toEqual(['unavailable'])
    // Nothing new is asked for while the host is down.
    const asked = created.length
    m.e.setView(ELSEWHERE, 14)
    flush()
    expect(created.length).toBe(asked)
    vi.advanceTimersByTime(15_000)
    const probes = m.probes()
    expect(probes).toHaveLength(2)
    fire(probes[1], 'load')
    expect(m.statuses).toEqual(['unavailable', 'ready'])
    flush()
    expect(m.base()).toHaveLength(9)
    expect(m.base().every((i) => !i.classList.contains('nd-map-on'))).toBe(true)
  })

  it('waits longer between each retry', () => {
    vi.useFakeTimers()
    const m = setup({ retryMs: 1_000, probeTimeoutMs: 100 })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    m.base().forEach((i) => fire(i, 'error'))
    fire(m.probes()[0], 'error')
    vi.advanceTimersByTime(1_000)
    expect(m.probes()).toHaveLength(2)
    fire(m.probes()[1], 'error')
    vi.advanceTimersByTime(1_000)
    expect(m.probes()).toHaveLength(2)
    vi.advanceTimersByTime(1_000)
    expect(m.probes()).toHaveLength(3)
  })
})

describe('MapEngine tile retries', () => {
  it('asks again for a tile that failed after the map loaded, waiting longer each time', () => {
    vi.useFakeTimers()
    const m = setup({ tileRetryMs: 2_000 })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const [first, second] = m.base()
    fire(first, 'load')
    const url = second.getAttribute('src')!
    const asked = () => created.filter((i) => firstSrc.get(i) === url).length
    fire(second, 'error')
    expect(second.isConnected).toBe(false)
    vi.advanceTimersByTime(1_999)
    expect(asked()).toBe(1)
    vi.advanceTimersByTime(1)
    expect(asked()).toBe(2)
    const again = m.base().find((i) => i.getAttribute('src') === url)!
    expect(again.getAttribute('referrerpolicy')).toBe('no-referrer')
    fire(again, 'error')
    vi.advanceTimersByTime(2_000)
    expect(asked()).toBe(2)
    vi.advanceTimersByTime(2_000)
    expect(asked()).toBe(3)
    fire(m.base().find((i) => i.getAttribute('src') === url)!, 'load')
    expect(m.base().find((i) => i.getAttribute('src') === url)!.classList.contains('nd-map-on')).toBe(true)
  })

  it('stops after a few tries, for a tile the host simply has not got', () => {
    vi.useFakeTimers()
    const m = setup({ tileRetryMs: 100 })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const [first, second] = m.base()
    fire(first, 'load')
    const url = second.getAttribute('src')!
    for (let i = 0; i < 10; i++) {
      const live = m.base().find((img) => img.getAttribute('src') === url)
      if (live) fire(live, 'error')
      vi.advanceTimersByTime(60_000)
    }
    expect(created.filter((i) => firstSrc.get(i) === url)).toHaveLength(6)
  })

  it('lets a failed tile go once it leaves the view, and asks afresh when it is back', () => {
    vi.useFakeTimers()
    const m = setup({ tileRetryMs: 2_000 })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const [first, second] = m.base()
    fire(first, 'load')
    const url = second.getAttribute('src')!
    fire(second, 'error')
    m.e.setView(ELSEWHERE, 14)
    flush()
    vi.advanceTimersByTime(2_000)
    expect(created.filter((i) => firstSrc.get(i) === url)).toHaveLength(1)
    m.e.setView(CENTRE, 14)
    flush()
    expect(created.filter((i) => firstSrc.get(i) === url)).toHaveLength(2)
  })
})

/** jsdom has no PointerEvent or Touch, so build the fields the engine reads. */
function pointer(type: string, id: number, x: number, y: number, pointerType = 'touch'): Event {
  const ev = new MouseEvent(type, { clientX: x, clientY: y, bubbles: true, cancelable: true })
  Object.defineProperty(ev, 'pointerId', { value: id })
  Object.defineProperty(ev, 'pointerType', { value: pointerType })
  return ev
}

function touches(n: number): Event {
  const ev = new Event('touchmove', { bubbles: true, cancelable: true })
  Object.defineProperty(ev, 'touches', { value: Array.from({ length: n }, () => ({})) })
  return ev
}

describe('MapEngine cooperative touch', () => {
  it('leaves one finger to the page and says to use two', () => {
    const passed = vi.fn()
    const m = setup({ cooperative: true, onTouchPassed: passed })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const before = m.e.view.center
    m.viewport.dispatchEvent(pointer('pointerdown', 1, 200, 200))
    for (let i = 1; i <= 5; i++) m.viewport.dispatchEvent(pointer('pointermove', 1, 200 - i * 10, 200))
    flush(5)
    expect(m.e.view.center.lon).toBeCloseTo(before.lon, 9)
    expect(passed).toHaveBeenCalledOnce()
    const one = touches(1)
    m.viewport.dispatchEvent(one)
    expect(one.defaultPrevented).toBe(false)
  })

  it('moves the map with two fingers, and keeps them from the page', () => {
    const m = setup({ cooperative: true })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const before = m.e.view.center
    const two = touches(2)
    m.viewport.dispatchEvent(two)
    expect(two.defaultPrevented).toBe(true)
    m.viewport.dispatchEvent(pointer('pointerdown', 1, 200, 200))
    m.viewport.dispatchEvent(pointer('pointerdown', 2, 300, 200))
    for (let i = 1; i <= 5; i++) {
      m.viewport.dispatchEvent(pointer('pointermove', 1, 200 - i * 10, 200))
      m.viewport.dispatchEvent(pointer('pointermove', 2, 300 - i * 10, 200))
    }
    flush(3)
    expect(m.e.view.center.lon).toBeGreaterThan(before.lon)
    expect(m.e.zoom).toBeCloseTo(14, 6)
  })

  it('pans with one finger when not cooperative', () => {
    const m = setup({ cooperative: false })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const before = m.e.view.center
    m.viewport.dispatchEvent(pointer('pointerdown', 1, 200, 200))
    for (let i = 1; i <= 5; i++) m.viewport.dispatchEvent(pointer('pointermove', 1, 200 - i * 10, 200))
    flush(3)
    expect(m.e.view.center.lon).toBeGreaterThan(before.lon)
  })
})

describe('MapEngine gestures and keys', () => {
  it('settles a wheel zoom on a whole zoom level, then drops will-change', () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const wheel = new WheelEvent('wheel', { deltaY: -100, clientX: 256, clientY: 256, cancelable: true })
    m.viewport.dispatchEvent(wheel)
    expect(wheel.defaultPrevented).toBe(true)
    flush()
    expect(Number.isInteger(m.e.zoom)).toBe(false)
    expect(m.baseStage.querySelector('.nd-map-level')!.classList.contains('nd-map-rest')).toBe(false)
    vi.advanceTimersByTime(200)
    flush(40)
    expect(Number.isInteger(m.e.zoom)).toBe(true)
    for (const level of m.baseStage.querySelectorAll('.nd-map-level')) expect(level.classList.contains('nd-map-rest')).toBe(true)
  })

  it('leaves a plain wheel to the page when cooperative', () => {
    const passed = vi.fn()
    const m = setup({ cooperative: true, onWheelPassed: passed })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const plain = new WheelEvent('wheel', { deltaY: 100, cancelable: true })
    m.viewport.dispatchEvent(plain)
    expect(plain.defaultPrevented).toBe(false)
    expect(passed).toHaveBeenCalledOnce()
    const pinch = new WheelEvent('wheel', { deltaY: 100, ctrlKey: true, cancelable: true })
    m.viewport.dispatchEvent(pinch)
    expect(pinch.defaultPrevented).toBe(true)
  })

  it('pans with the arrow keys and zooms with plus and minus', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const key = (k: string) => {
      const ev = new KeyboardEvent('keydown', { key: k, cancelable: true })
      m.viewport.dispatchEvent(ev)
      return ev
    }
    const before = m.e.view.center
    expect(key('ArrowRight').defaultPrevented).toBe(true)
    flush(30)
    expect(m.e.view.center.lon).toBeGreaterThan(before.lon)
    expect(m.e.view.center.lat).toBeCloseTo(before.lat, 9)
    key('+')
    flush(30)
    expect(m.e.zoom).toBe(15)
    key('-')
    key('-')
    flush(30)
    expect(m.e.zoom).toBe(13)
    expect(key('a').defaultPrevented).toBe(false)
  })

  it('ignores input when static', () => {
    const m = setup({ interactive: false })
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    flush()
    const wheel = new WheelEvent('wheel', { deltaY: -100, cancelable: true })
    m.viewport.dispatchEvent(wheel)
    m.viewport.dispatchEvent(new KeyboardEvent('keydown', { key: '+' }))
    flush(30)
    expect(wheel.defaultPrevented).toBe(false)
    expect(m.e.zoom).toBe(14)
    expect(m.tiles().length).toBeGreaterThan(0)
  })

  it('places points on screen and back', () => {
    const m = setup()
    m.e.setSize(512, 512)
    m.e.setView(CENTRE, 14)
    expect(m.e.toScreen(CENTRE)).toEqual({ x: 256, y: 256 })
    const east = m.e.toLatLon(256 + TILE_SIZE, 256)
    expect(m.e.toScreen(east).x).toBeCloseTo(256 + TILE_SIZE, 6)
    expect(m.e.contains(CENTRE, 24)).toBe(true)
    expect(m.e.contains(ELSEWHERE)).toBe(false)
  })
})
