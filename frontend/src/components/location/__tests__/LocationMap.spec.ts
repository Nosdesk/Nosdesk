/**
 * <LocationMap> as a page sees it. jsdom lays nothing out and loads no
 * images, so the map gets its size from a ResizeObserver stand-in and the
 * spec fires each tile's load or error itself. Specs about tiles assert
 * there are some first, so an empty map can't pass. Strings resolve to their
 * message ids (no catalogue is loaded).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import type { VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import LocationMap from '../LocationMap.vue'
import type { MapPin } from '../types'
import { DEFAULT_TILE_SOURCE, SPIKE_TILE_SOURCE, landColour } from '@nosdesk/core/utils/mapTiles'
import { openExternalUrl } from '@/platform'

vi.mock(import('@/platform'), async (importOriginal) => ({
  ...(await importOriginal()),
  openExternalUrl: vi.fn(async () => undefined),
}))

const SIZE = { width: 480, height: 270 }

class SizedResizeObserver {
  constructor(private cb: ResizeObserverCallback) {}
  observe(target: Element) {
    this.cb([{ target, contentRect: { ...SIZE, x: 0, y: 0, top: 0, left: 0, right: SIZE.width, bottom: SIZE.height } } as unknown as ResizeObserverEntry], this as unknown as ResizeObserver)
  }
  unobserve() {}
  disconnect() {}
}

let created: Array<{ img: HTMLImageElement; src: string }> = []
let wrapper: VueWrapper | null = null

beforeEach(() => {
  created = []
  vi.mocked(openExternalUrl).mockClear()
  vi.stubGlobal('ResizeObserver', SizedResizeObserver)
  vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => setTimeout(() => cb(performance.now()), 0) as unknown as number)
  vi.stubGlobal('cancelAnimationFrame', (id: number) => clearTimeout(id))
  const make = Document.prototype.createElement
  const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src')!
  vi.spyOn(document, 'createElement').mockImplementation(function (tag: string, opts?: ElementCreationOptions) {
    const el = make.call(document, tag, opts)
    if (el instanceof HTMLImageElement) {
      Object.defineProperty(el, 'src', {
        configurable: true,
        get: () => src.get!.call(el),
        set: (v: string) => {
          if (!created.some((c) => c.img === el)) created.push({ img: el, src: v })
          src.set!.call(el, v)
        },
      })
    }
    return el
  } as typeof document.createElement)
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

const frames = async (n = 3) => {
  for (let i = 0; i < n; i++) {
    await new Promise((r) => setTimeout(r, 1))
    await nextTick()
  }
}

async function mount(props: Record<string, unknown>) {
  wrapper = mountWithProviders(LocationMap, { tileSource: SPIKE_TILE_SOURCE, ...props })
  await frames()
  return wrapper
}

const tiles = () => [...document.querySelectorAll<HTMLImageElement>('img.nd-map-tile')]
const fire = (img: HTMLImageElement, type: 'load' | 'error') => img.dispatchEvent(new Event(type))
const pin = (over: Partial<MapPin> = {}): MapPin => ({
  id: 'p',
  label: '2 Swanston St, Melbourne VIC 3000',
  lat: -37.8179,
  lon: 144.9671,
  precision: 'house',
  placeConfirmed: true,
  ...over,
})

describe('LocationMap tiles', () => {
  it('draws tiles from the source, every one with no referrer', async () => {
    await mount({ pins: [pin()] })
    const imgs = tiles()
    expect(imgs.length).toBeGreaterThan(0)
    for (const img of imgs) {
      expect(img.getAttribute('referrerpolicy')).toBe('no-referrer')
      expect(img.getAttribute('src')).toMatch(/^https:\/\/maps-spike\.nosdesk\.dev\/light\/\d+\/\d+\/\d+\.(base|lbl)\.svg$/)
    }
  })

  it('paints the land colour behind the tiles', async () => {
    const w = await mount({ pins: [pin()] })
    expect((w.find('.nd-location-map').element as HTMLElement).style.backgroundColor).toBe('rgb(244, 241, 234)')
    expect(landColour('light')).toBe('#f4f1ea')
  })
})

describe('LocationMap pins', () => {
  it.each([
    ['an exact house', pin(), 'solid', null],
    ['a street match', pin({ precision: 'street' }), 'hollow', 'location-map-approximate-street'],
    ['a neighbouring suburb', pin({ placeConfirmed: false }), 'hollow', 'location-map-approximate-place'],
    ['a town', pin({ precision: 'locality', locality: 'Windsor' }), 'area', 'location-map-approximate-locality'],
    ['a town with no name', pin({ precision: 'locality' }), 'area', 'location-map-approximate-town'],
    ['no precision at all', pin({ precision: null }), 'hollow', 'location-map-approximate-unknown'],
    ['a pin set by hand', pin({ precision: null, source: 'manual' }), 'solid', null],
  ])('draws %s as %s, with its reason in words', async (_name, p, kind, reason) => {
    const w = await mount({ pins: [p] })
    expect(w.find('[data-map-pin]').attributes('data-kind')).toBe(kind)
    const chip = w.find('[data-testid="location-map-approximate"]')
    if (reason) expect(chip.text()).toBe(reason)
    else expect(chip.exists()).toBe(false)
    const name = w.find('[data-map-pin] [aria-label]').attributes('aria-label')
    expect(name).toBe(reason ? 'location-map-pin-approximate' : p.label)
  })

  it('selects a pin on click and reports the one the pointer is over', async () => {
    const w = await mount({
      selectable: true,
      pins: [pin({ id: 'a', label: 'Head office' }), pin({ id: 'b', label: 'Depot', lat: -37.8166, lon: 144.9458 })],
    })
    const depot = w.find('button[aria-label="Depot"]')
    await depot.trigger('click')
    expect(w.findComponent(LocationMap).emitted('update:selected')).toEqual([['b']])
    await depot.trigger('pointerenter')
    await depot.trigger('pointerleave')
    expect(w.findComponent(LocationMap).emitted('update:highlighted')).toEqual([['b'], [null]])
  })

  it('names the selected pin beside it and keeps it out of clusters', async () => {
    const near = [
      pin({ id: 'a', label: 'Head office', lat: -37.8146, lon: 144.9703 }),
      pin({ id: 'b', label: 'Annex', lat: -37.8141, lon: 144.9712 }),
      pin({ id: 'c', label: 'Studio', lat: -37.8158, lon: 144.9697 }),
      pin({ id: 'd', label: 'Warehouse', lat: -37.8357, lon: 144.7975 }),
    ]
    const w = await mount({ pins: near, zoom: 11, selectable: true })
    expect(w.findAll('[data-kind="cluster"]').map((c) => c.text())).toEqual(['3'])
    await w.setProps({ selected: 'a' })
    await frames()
    expect(w.findAll('[data-kind="cluster"]').map((c) => c.text())).toEqual(['2'])
    expect(w.find('.nd-map-selected .nd-map-label').text()).toBe('Head office')
  })

  it('splits clusters when zoomed in', async () => {
    const near = [
      pin({ id: 'a', lat: -37.8146, lon: 144.9703 }),
      pin({ id: 'b', lat: -37.8141, lon: 144.9712 }),
    ]
    const w = await mount({ pins: near, zoom: 17, cluster: true })
    expect(w.findAll('[data-kind="cluster"]')).toHaveLength(0)
    expect(w.findAll('[data-kind="solid"]')).toHaveLength(2)
  })
})

describe('LocationMap attribution', () => {
  it('credits OpenStreetMap, linked, and Protomaps, always', async () => {
    const w = await mount({ pins: [pin()] })
    const credit = w.find('[data-testid="location-map-credit"]')
    expect(credit.find('a[href="https://www.openstreetmap.org/copyright"]').text()).toBe('OpenStreetMap contributors')
    expect(credit.text()).toContain('Protomaps')
    expect(credit.text()).not.toContain('ESA WorldCover')
  })

  it('credits ESA WorldCover while the landcover layer is drawn', async () => {
    const w = await mount({ center: { lat: -25, lon: 134 }, zoom: 4 })
    expect(w.find('[data-testid="location-map-credit"]').text()).toContain(
      'ESA WorldCover project 2020 / Contains modified Copernicus Sentinel data (2020) processed by ESA WorldCover consortium',
    )
  })
})

describe('LocationMap when tiles fail', () => {
  it('keeps the pins on the land colour, with the address and Open in Maps at the foot', async () => {
    const w = await mount({ pins: [pin()] })
    const base = tiles().filter((i) => i.getAttribute('src')!.endsWith('.base.svg'))
    expect(base.length).toBeGreaterThan(0)
    base.forEach((i) => fire(i, 'error'))
    const probe = created.find((c) => c.src.endsWith('/light/0/0/0.base.svg'))
    expect(probe).toBeDefined()
    expect(probe!.img.getAttribute('referrerpolicy')).toBe('no-referrer')
    fire(probe!.img, 'error')
    await frames()
    expect(w.findComponent(LocationMap).emitted('status')).toContainEqual(['unavailable'])
    const foot = w.find('[data-testid="location-map-unavailable"]')
    expect(foot.text()).toContain('location-map-unavailable')
    expect(foot.text()).toContain('2 Swanston St, Melbourne VIC 3000')
    expect(foot.find('a').attributes('href')).toBe('https://www.google.com/maps/search/?api=1&query=-37.817900,144.967100')
    expect(w.findAll('[data-map-pin]')).toHaveLength(1)
    expect((w.find('.nd-location-map').element as HTMLElement).style.backgroundColor).toBe('rgb(244, 241, 234)')
  })

  it('with no tile source, shows the address and Open in Maps and asks for nothing', async () => {
    const w = await mount({
      pins: [pin({ precision: 'street', label: 'Jane at home', address: 'High St, Windsor VIC 3181' })],
      tileSource: null,
    })
    const panel = w.find('[data-testid="location-map-panel"]')
    expect(panel.text()).toContain('High St, Windsor VIC 3181')
    // Approximate, so the maps app gets the text to look up, not a coarse pin.
    expect(panel.find('a').attributes('href')).toBe('https://www.google.com/maps/search/?api=1&query=High%20St%2C%20Windsor%20VIC%203181')
    expect(created).toHaveLength(0)
  })

  it('sends coordinates, not a site name, for an approximate pin with no address text', async () => {
    const w = await mount({ pins: [pin({ precision: 'street', label: 'Head office' })], tileSource: null })
    expect(w.find('[data-testid="location-map-panel"] a').attributes('href')).toBe(
      'https://www.google.com/maps/search/?api=1&query=-37.817900,144.967100',
    )
  })

  it('opens Open in Maps through the platform, so the phone app hands it to the system', async () => {
    const w = await mount({ pins: [pin()], tileSource: null })
    await w.find('[data-testid="location-map-panel"] a').trigger('click')
    expect(openExternalUrl).toHaveBeenCalledWith('https://www.google.com/maps/search/?api=1&query=-37.817900,144.967100')
  })
})

describe('LocationMap view', () => {
  const office = pin({ id: 'a', label: 'Head office', lat: -37.8146, lon: 144.9703 })
  const depot = pin({ id: 'b', label: 'Laverton depot', lat: -37.8357, lon: 144.7975 })

  beforeEach(() => {
    // Reduced motion, so a view change lands at once.
    vi.stubGlobal('matchMedia', (query: string) => ({
      matches: query.includes('reduced-motion'),
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    }))
  })

  type Exposed = { view: () => { zoom: number } | null; setView: (c: { lat: number; lon: number }, z: number) => void }

  it('keeps a zoomed-in view when the same pins arrive in a new array', async () => {
    const w = await mount({ pins: [office, depot] })
    const map = w.findComponent(LocationMap).vm as unknown as Exposed
    const fitted = map.view()!.zoom
    map.setView(office, 16)
    await frames()
    expect(map.view()!.zoom).toBe(16)
    expect(fitted).toBeLessThan(16)
    await w.setProps({ pins: [{ ...office }, { ...depot }] })
    await frames()
    expect(map.view()!.zoom).toBe(16)
  })

  it('looks again when a new pin lands out of view', async () => {
    const w = await mount({ pins: [office] })
    const map = w.findComponent(LocationMap).vm as unknown as Exposed
    const before = map.view()!.zoom
    await w.setProps({ pins: [office, depot] })
    await frames()
    expect(map.view()!.zoom).toBeLessThan(before)
  })
})

/** Fails every tile and the host check, so the map shows its fallback. */
async function failTiles() {
  tiles()
    .filter((i) => i.getAttribute('src')!.endsWith('.base.svg'))
    .forEach((i) => fire(i, 'error'))
  const probe = created.find((c) => c.src.endsWith('/0/0/0.base.svg'))!
  fire(probe.img, 'error')
  await frames()
}

/** jsdom lays nothing out; give every name a size so placement has work to do. */
function sizedLabels() {
  vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockReturnValue(100)
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockReturnValue(20)
}

/** A placed name's box in map pixels, or null when hidden. */
function labelBox(label: HTMLElement) {
  if (label.style.visibility === 'hidden') return null
  const mark = label.closest('[data-map-pin]') as HTMLElement
  const at = /translate3d\((-?[\d.]+)px,\s*(-?[\d.]+)px/.exec(mark.style.transform)!
  const off = /translate\((-?[\d.]+)px,\s*(-?[\d.]+)px\)/.exec(label.style.transform)!
  const x = Number(at[1]) + Number(off[1])
  const y = Number(at[2]) + Number(off[2])
  return { x, y, w: 100, h: 20, dx: Number(off[1]) }
}

describe('LocationMap names beside pins', () => {
  it('keeps a name inside the map, moving it left of a pin near the right edge', async () => {
    sizedLabels()
    const w = await mount({
      selectable: true,
      selected: 'east',
      pins: [pin({ id: 'west', label: 'West', lon: 144.9 }), pin({ id: 'east', label: 'East', lon: 145.0 })],
    })
    const label = w.find('.nd-map-selected .nd-map-label').element as HTMLElement
    const box = labelBox(label)!
    expect(box.dx).toBeLessThan(0)
    expect(box.x).toBeGreaterThanOrEqual(4)
    expect(box.x + box.w).toBeLessThanOrEqual(SIZE.width - 4)
  })

  it('keeps names from overlapping, hiding one with nowhere to go', async () => {
    sizedLabels()
    const spot = { lat: -37.8146, lon: 144.9703 }
    const many = Array.from({ length: 6 }, (_, i) => pin({ id: `p${i}`, label: `Place ${i}`, ...spot }))
    const w = await mount({ pins: many, cluster: false, zoom: 14 })
    await failTiles()
    const boxes = w.findAll('.nd-map-label').map((l) => labelBox(l.element as HTMLElement))
    expect(boxes).toHaveLength(6)
    const shown = boxes.filter((b) => b !== null)
    expect(shown.length).toBeGreaterThan(1)
    expect(shown.length).toBeLessThan(6)
    for (const a of shown) {
      for (const b of shown) {
        if (a === b) continue
        const overlap = a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
        expect(overlap).toBe(false)
      }
    }
  })
})

describe('LocationMap numbered pins and clusters', () => {
  it('draws a job\'s place in the day inside its mark and keeps it out of clusters', async () => {
    const near = [
      pin({ id: 'a', label: 'Leaking tap', order: 1, lat: -37.8146, lon: 144.9703 }),
      pin({ id: 'b', label: 'Hot water', order: 2, lat: -37.8141, lon: 144.9712 }),
      pin({ id: 'c', label: 'Town job', order: 3, precision: 'locality', lat: -37.8158, lon: 144.9697 }),
    ]
    const w = await mount({ pins: near, zoom: 11 })
    expect(w.findAll('[data-kind="cluster"]')).toHaveLength(0)
    expect(w.findAll('.nd-map-order').map((o) => o.text())).toEqual(['1', '2', '3'])
    expect(w.find('[data-map-pin] [aria-label]').attributes('aria-label')).toBe('location-map-pin-numbered')
  })

  it('lifts a cluster when a list points at one of its pins, and names that pin beside it', async () => {
    const near = [
      pin({ id: 'a', label: 'Head office', lat: -37.8146, lon: 144.9703 }),
      pin({ id: 'b', label: 'Annex', lat: -37.8141, lon: 144.9712 }),
    ]
    const w = await mount({ pins: near, zoom: 11 })
    expect(w.find('[data-testid="location-map-cluster-label"]').exists()).toBe(false)
    await w.setProps({ highlighted: 'b' })
    await frames()
    expect(w.find('[data-kind="cluster"]').classes()).toContain('nd-map-highlighted')
    expect(w.find('[data-testid="location-map-cluster-label"]').text()).toBe('Annex')
  })

  it('marks the selected pin apart from the rest', async () => {
    const w = await mount({
      selectable: true,
      selected: 'b',
      pins: [pin({ id: 'a', label: 'Head office' }), pin({ id: 'b', label: 'Depot', lat: -37.8166, lon: 144.9458 })],
    })
    const selected = w.findAll('[data-map-pin]').filter((m) => m.classes().includes('nd-map-selected'))
    expect(selected).toHaveLength(1)
    expect(selected[0].find('[aria-label]').attributes('aria-label')).toBe('Depot')
  })
})

describe('LocationMap sources and scrolling', () => {
  it('is cooperative unless told otherwise', async () => {
    const w = await mount({ pins: [pin()] })
    expect(w.find('.nd-location-map').classes()).toContain('nd-map-cooperative')
    const plain = new WheelEvent('wheel', { deltaY: 100, cancelable: true })
    w.find('.nd-map-viewport').element.dispatchEvent(plain)
    expect(plain.defaultPrevented).toBe(false)
    await w.setProps({ cooperative: false })
    expect(w.find('.nd-location-map').classes()).not.toContain('nd-map-cooperative')
  })

  it('reads the archive version the server names, and ignores one the service would refuse', async () => {
    await mount({ pins: [pin()], tileSource: DEFAULT_TILE_SOURCE, tileVersion: '20270101' })
    expect(tiles()[0].getAttribute('src')).toMatch(/^https:\/\/maps\.nosdesk\.com\/20270101\/light\//)
    wrapper!.unmount()
    wrapper = null
    document.body.innerHTML = ''
    await mount({ pins: [pin()], tileSource: DEFAULT_TILE_SOURCE, tileVersion: '../../x' })
    expect(tiles()[0].getAttribute('src')).toMatch(/^https:\/\/maps\.nosdesk\.com\/20261103\/light\//)
  })
})

describe('LocationMap modes', () => {
  it('is a picture in a card: no controls, no focus stop, still tiled', async () => {
    const w = await mount({ pins: [pin()], interactive: false })
    const viewport = w.find('.nd-map-viewport')
    expect(viewport.attributes('role')).toBe('img')
    expect(viewport.attributes('tabindex')).toBeUndefined()
    expect(w.find('button[aria-label="location-map-zoom-in"]').exists()).toBe(false)
    expect(w.find('[data-map-pin] button').exists()).toBe(false)
    expect(tiles().length).toBeGreaterThan(0)
  })

  it('is a region with zoom buttons and a keyboard hint when interactive', async () => {
    const w = await mount({ pins: [pin()] })
    const viewport = w.find('.nd-map-viewport')
    expect(viewport.attributes('role')).toBe('region')
    expect(viewport.attributes('tabindex')).toBe('0')
    const hint = document.getElementById(viewport.attributes('aria-describedby')!)
    expect(hint?.textContent).toContain('location-map-keyboard-hint')
    expect(w.find('button[aria-label="location-map-zoom-in"]').exists()).toBe(true)
  })

  it('emits the point under a fixed centre pin', async () => {
    const center = { lat: -37.8136, lon: 144.9631 }
    const w = await mount({ centerPin: true, center, zoom: 16 })
    expect(w.find('.nd-map-center').exists()).toBe(true)
    const [[point]] = w.findComponent(LocationMap).emitted('center') as [[{ lat: number; lon: number }]]
    expect(point.lat).toBeCloseTo(center.lat, 6)
    expect(point.lon).toBeCloseTo(center.lon, 6)
  })

  it('emits a moved pin from the arrow keys', async () => {
    const w = await mount({ pins: [pin({ id: 'm', draggable: true, source: 'manual', precision: null })] })
    await w.find('[data-map-pin] button').trigger('keydown', { key: 'ArrowRight' })
    const [[moved]] = w.findComponent(LocationMap).emitted('move') as [[{ id: string; lat: number; lon: number }]]
    expect(moved.id).toBe('m')
    expect(moved.lon).toBeGreaterThan(144.9671)
    expect(moved.lat).toBeCloseTo(-37.8179, 6)
  })
})
