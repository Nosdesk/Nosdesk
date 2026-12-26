/**
 * <LocationMap> as a page sees it. jsdom lays nothing out and loads no
 * images, so the map gets its size from a ResizeObserver stand-in and the
 * spec fires each tile's load or error itself. Specs about tiles assert
 * there are some first, so an empty map can't pass. Strings resolve to their
 * message ids (no catalogue is loaded).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import LocationMap from '../LocationMap.vue'
import type { MapPin } from '../types'
import { DEFAULT_TILE_SOURCE, SPIKE_TILE_SOURCE, landColour, project, unproject, worldSize } from '@nosdesk/core/utils/mapTiles'
import { openExternalUrl } from '@/platform'

vi.mock(import('@/platform'), async (importOriginal) => ({
  ...(await importOriginal()),
  openExternalUrl: vi.fn(async () => undefined),
}))

const SIZE = { width: 480, height: 270 }

/** What the stand-in observer reports: the map's size for the map, and
 *  plausible sizes for the overlays it measures. `credit` is the full
 *  credit's width on one line. */
const overlays = { credit: 220, foot: 18, controls: { width: 34, height: 66 }, chip: { width: 160, height: 24 } }

function sizeOf(target: Element): { width: number; height: number } {
  if (target.classList.contains('nd-map-viewport')) return SIZE
  if (target.classList.contains('nd-map-credit-measure')) return { width: overlays.credit, height: 14 }
  if (target.classList.contains('nd-map-foot')) return { width: SIZE.width, height: overlays.foot }
  if (target.classList.contains('nd-map-controls')) return overlays.controls
  if (target.matches('[data-testid="location-map-approximate"]')) return overlays.chip
  return { width: 0, height: 0 }
}

class SizedResizeObserver {
  constructor(private cb: ResizeObserverCallback) {}
  observe(target: Element) {
    const { width, height } = sizeOf(target)
    this.cb([{ target, contentRect: { width, height, x: 0, y: 0, top: 0, left: 0, right: width, bottom: height } } as unknown as ResizeObserverEntry], this as unknown as ResizeObserver)
  }
  unobserve() {}
  disconnect() {}
}

let created: Array<{ img: HTMLImageElement; src: string }> = []
let wrapper: VueWrapper | null = null

beforeEach(() => {
  created = []
  overlays.credit = 220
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

  const creditsLink = (w: VueWrapper) =>
    w.find('[data-testid="location-map-credit"] [data-testid="location-map-credits-link"]')

  // Every surface draws its map through this component in one of these
  // forms, and no prop takes the credit or its link away.
  it.each<[string, Record<string, unknown>]>([
    ['an interactive map', {}],
    ['a static card', { interactive: false }],
    ['a fixed centre pin', { centerPin: true, center: { lat: -37.8179, lon: 144.9671 } }],
    ['numbered pins', { pins: [pin({ order: 1 }), pin({ id: 'q', order: 2, lat: -37.81, lon: 144.96 })] }],
    ['selectable pins in clusters', { selectable: true, cluster: true }],
    ['a map with every optional part off', { cluster: false, cooperative: false, fallbackFoot: false, approximateChip: false }],
  ])('links the credit on %s to the credits page', async (_name, props) => {
    const w = await mount({ pins: [pin()], ...props })
    const link = creditsLink(w)
    expect(link.exists()).toBe(true)
    expect(link.attributes('href')).toBe('/places/credits')
    expect(link.text()).toBe('location-map-credits-link')
    // The credit's own wording and link stay as they were.
    expect(w.find('[data-testid="location-map-credit"] a[href="https://www.openstreetmap.org/copyright"]').text()).toBe(
      'OpenStreetMap contributors',
    )
  })

  it('keeps the credit and its link when the tiles fail', async () => {
    const w = await mount({ pins: [pin()] })
    expect(tiles().length).toBeGreaterThan(0)
    await failTiles()
    expect(w.find('[data-testid="location-map-unavailable"]').exists()).toBe(true)
    expect(creditsLink(w).attributes('href')).toBe('/places/credits')
  })

  it("opens the credits page in the map's workspace, without leaving the app", async () => {
    const Page = defineComponent({ render: () => h('div') })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/:workspace?/tickets/:id', name: 'ticket', component: Page },
        { path: '/:workspace?/places/credits', name: 'place-credits', component: Page },
      ],
    })
    await router.push('/acme/tickets/5')
    wrapper = mountWithProviders(LocationMap, { tileSource: SPIKE_TILE_SOURCE, pins: [pin()] }, {}, [router])
    await frames()
    const link = creditsLink(wrapper)
    expect(link.attributes('href')).toBe('/acme/places/credits')
    await link.trigger('click', { button: 0 })
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/acme/places/credits')
  })

  it('opens the credits in a new tab from inside a dialog, keeping the choice there', async () => {
    const Page = defineComponent({ render: () => h('div') })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/:workspace?/tickets/:id', name: 'ticket', component: Page },
        { path: '/:workspace?/places/credits', name: 'place-credits', component: Page },
      ],
    })
    await router.push('/acme/tickets/5')
    const InDialog = defineComponent({
      render: () => h('div', { role: 'dialog' }, [h(LocationMap, { tileSource: SPIKE_TILE_SOURCE, pins: [pin()], centerPin: true })]),
    })
    wrapper = mountWithProviders(InDialog, {}, {}, [router])
    await frames()
    const link = creditsLink(wrapper)
    expect(link.attributes('href')).toBe('/acme/places/credits')
    expect(link.attributes('target')).toBe('_blank')
    expect(link.attributes('rel')).toBe('noopener noreferrer')
    await link.trigger('click', { button: 0 })
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/acme/tickets/5')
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

const TRANSLATE = /translate\((-?[\d.]+)px,\s*(-?[\d.]+)px\)/

/** A placed name's box in map pixels, or null when hidden. */
function labelBox(label: HTMLElement) {
  if (label.style.visibility === 'hidden') return null
  const mark = label.closest('[data-map-pin]') as HTMLElement
  const at = /translate3d\((-?[\d.]+)px,\s*(-?[\d.]+)px/.exec(mark.style.transform)!
  // A fanned pin's name hangs off the moved pin.
  const fan = TRANSLATE.exec((label.closest('.nd-map-fan') as HTMLElement | null)?.style.transform ?? '')
  const off = TRANSLATE.exec(label.style.transform)!
  const x = Number(at[1]) + Number(fan?.[1] ?? 0) + Number(off[1])
  const y = Number(at[2]) + Number(fan?.[2] ?? 0) + Number(off[2])
  return { x, y, w: 100, h: 20, dx: Number(off[1]), dy: Number(off[2]) }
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

/** Reduced motion, so a view change lands at once. */
function reducedMotion() {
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
}

type Placer = { setView: (c: { lat: number; lon: number }, z: number) => void }

/** A view at zoom 15 and the point under each map pixel in it, so a spec
 *  can put pins exactly where it wants them on screen. */
const VIEW = { center: { lat: -37.8146, lon: 144.9703 }, zoom: 15 }
function under(x: number, y: number) {
  const c = project(VIEW.center)
  const s = worldSize(VIEW.zoom)
  return unproject({ x: c.x + (x - SIZE.width / 2) / s, y: c.y + (y - SIZE.height / 2) / s })
}

async function placeView(w: VueWrapper) {
  ;(w.findComponent(LocationMap).vm as unknown as Placer).setView(VIEW.center, VIEW.zoom)
  await frames()
}

/** The zoom buttons' box, from the sizes the stand-in observer reports. */
const CONTROLS = [SIZE.width - 8 - overlays.controls.width, 8, overlays.controls.width, overlays.controls.height] as const

describe('LocationMap with a card that shows the address itself', () => {
  it('keeps the land colour and the pins when tiles fail, with no second address line', async () => {
    const w = await mount({ pins: [pin()], interactive: false, fallbackFoot: false })
    await failTiles()
    expect(w.findComponent(LocationMap).emitted('status')).toContainEqual(['unavailable'])
    expect(w.find('.nd-location-map').attributes('data-status')).toBe('unavailable')
    expect(w.find('[data-testid="location-map-unavailable"]').exists()).toBe(false)
    expect(w.findAll('a').map((a) => a.text())).not.toContain('location-map-open-in-maps')
    expect(w.findAll('[data-map-pin]')).toHaveLength(1)
    expect((w.find('.nd-location-map').element as HTMLElement).style.backgroundColor).toBe('rgb(244, 241, 234)')
    // The credit stays.
    expect(w.find('[data-testid="location-map-credit"]').text()).toContain('OpenStreetMap contributors')
  })

  it.each([
    ['a street match', pin({ precision: 'street' }), 'hollow'],
    ['a town', pin({ precision: 'locality', locality: 'Windsor' }), 'area'],
  ])('can leave out the Approximate chip for %s, and the mark and its name still say so', async (_name, p, kind) => {
    const w = await mount({ pins: [p], approximateChip: false })
    expect(w.find('[data-testid="location-map-approximate"]').exists()).toBe(false)
    expect(w.find('[data-map-pin]').attributes('data-kind')).toBe(kind)
    expect(w.find('[data-map-pin] [aria-label]').attributes('aria-label')).toBe('location-map-pin-approximate')
  })
})

describe('LocationMap selected name by the zoom buttons', () => {
  beforeEach(() => {
    reducedMotion()
    sizedLabels()
  })

  it('tucks the name in beside the zoom buttons when the middle spot is under them', async () => {
    // The pin sits left of the buttons; a neighbour holds its left side.
    const w = await mount({
      selectable: true,
      selected: 'near',
      zoom: VIEW.zoom,
      pins: [pin({ id: 'near', label: 'North yard', ...under(400, 70) }), pin({ id: 'west', label: 'West yard', ...under(330, 70) })],
    })
    await placeView(w)
    const label = w.find('.nd-map-selected .nd-map-label').element as HTMLElement
    const box = labelBox(label)!
    expect(box).not.toBeNull()
    expect(label.classList.contains('nd-map-label-bar')).toBe(false)
    // Below the pin, and clear of the buttons on their left.
    expect(box.dy).toBe(6)
    expect(box.x + box.w).toBeLessThanOrEqual(CONTROLS[0] - 4)
    expect(box.x).toBeLessThanOrEqual(400)
    expect(box.x + box.w).toBeGreaterThanOrEqual(400)
  })

  it('puts the name in a bar inside the top edge when there is no room beside the pin', async () => {
    const w = await mount({
      selectable: true,
      selected: 'near',
      zoom: VIEW.zoom,
      pins: [pin({ id: 'near', label: 'North yard', ...under(450, 60) }), pin({ id: 'west', label: 'West yard', ...under(370, 60) })],
    })
    await placeView(w)
    const label = w.find('.nd-map-selected .nd-map-label').element as HTMLElement
    const box = labelBox(label)!
    expect(box).not.toBeNull()
    expect(label.classList.contains('nd-map-label-bar')).toBe(true)
    expect([box.x, box.y]).toEqual([8, 8])
    // Left of the zoom buttons, however long the name.
    expect(Number.parseFloat(label.style.maxWidth)).toBeLessThanOrEqual(CONTROLS[0] - 8 - 8)
  })

  it('puts the bar under the Approximate chip when the chip shows', async () => {
    const w = await mount({
      selectable: true,
      selected: 'near',
      zoom: VIEW.zoom,
      pins: [
        pin({ id: 'near', label: 'North yard', precision: 'street', ...under(450, 60) }),
        pin({ id: 'west', label: 'West yard', ...under(370, 60) }),
      ],
    })
    await placeView(w)
    expect(w.find('[data-testid="location-map-approximate"]').exists()).toBe(true)
    const label = w.find('.nd-map-selected .nd-map-label').element as HTMLElement
    const box = labelBox(label)!
    expect(label.classList.contains('nd-map-label-bar')).toBe(true)
    expect([box.x, box.y]).toEqual([8, 8 + overlays.chip.height + 4])
  })

  it('draws no bar for a selected pin out of view', async () => {
    const w = await mount({
      selectable: true,
      selected: 'away',
      zoom: VIEW.zoom,
      pins: [pin({ id: 'away', label: 'Far yard', ...under(700, 60) }), pin({ id: 'west', label: 'West yard', ...under(370, 60) })],
    })
    // Selecting brings a pin into view; move away from it again.
    await placeView(w)
    const label = w.find('.nd-map-selected .nd-map-label').element as HTMLElement
    expect(label.style.visibility).toBe('hidden')
  })
})

describe('LocationMap credit when it will not fit on one line', () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    overlays.credit = 600
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  const toggle = (w: VueWrapper) => w.find('[data-testid="location-map-credit-toggle"]')
  const text = (w: VueWrapper) => w.find('[data-testid="location-map-credit"] > span')
  const visible = (w: VueWrapper) => (text(w).element as HTMLElement).style.display !== 'none'

  it('stays in full while it fits', async () => {
    overlays.credit = 220
    const w = await mount({ pins: [pin()], interactive: false })
    vi.advanceTimersByTime(6000)
    await frames()
    expect(toggle(w).exists()).toBe(false)
    expect(visible(w)).toBe(true)
  })

  it('shows in full first, then folds into a © button after five seconds', async () => {
    const w = await mount({ pins: [pin()], interactive: false })
    expect(toggle(w).exists()).toBe(false)
    expect(text(w).find('a[href="https://www.openstreetmap.org/copyright"]').exists()).toBe(true)
    expect(visible(w)).toBe(true)
    vi.advanceTimersByTime(5000)
    await frames()
    expect(toggle(w).exists()).toBe(true)
    expect(toggle(w).attributes('aria-label')).toBe('location-map-credits')
    expect(toggle(w).attributes('aria-expanded')).toBe('false')
    expect(toggle(w).attributes('aria-controls')).toBe(text(w).attributes('id'))
    expect(visible(w)).toBe(false)
  })

  it('opens and folds again on a tap, keeping the links and wording', async () => {
    const w = await mount({ pins: [pin()], interactive: false })
    vi.advanceTimersByTime(5000)
    await frames()
    await toggle(w).trigger('pointerdown')
    await toggle(w).trigger('click')
    expect(toggle(w).attributes('aria-expanded')).toBe('true')
    expect(visible(w)).toBe(true)
    expect(text(w).find('a[href="https://www.openstreetmap.org/copyright"]').text()).toBe('OpenStreetMap contributors')
    expect(text(w).text()).toContain('Protomaps')
    expect(text(w).find('[data-testid="location-map-credits-link"]').attributes('href')).toBe('/places/credits')
    await toggle(w).trigger('click')
    expect(toggle(w).attributes('aria-expanded')).toBe('false')
    expect(visible(w)).toBe(false)
  })

  it('opens on keyboard focus, stays open while focus is inside, and folds on Escape', async () => {
    const w = await mount({ pins: [pin()], interactive: false })
    vi.advanceTimersByTime(5000)
    await frames()
    const credit = w.find('[data-testid="location-map-credit"]')
    // A static card's credit button is still a focus stop.
    expect(toggle(w).element.tagName).toBe('BUTTON')
    expect(toggle(w).attributes('tabindex')).toBeUndefined()
    await credit.trigger('focusin')
    expect(visible(w)).toBe(true)
    const link = text(w).find('a').element
    await toggle(w).trigger('focusout', { relatedTarget: link })
    expect(visible(w)).toBe(true)
    await credit.trigger('keydown', { key: 'Escape' })
    expect(visible(w)).toBe(false)
    await credit.trigger('focusin')
    await credit.trigger('focusout', { relatedTarget: document.body })
    expect(visible(w)).toBe(false)
  })

  it('starts the five seconds when the credit comes on screen, not at mount', async () => {
    let seen: IntersectionObserverCallback | null = null
    vi.stubGlobal(
      'IntersectionObserver',
      class {
        constructor(cb: IntersectionObserverCallback) {
          seen = cb
        }
        observe() {}
        disconnect() {}
      },
    )
    const w = await mount({ pins: [pin()], interactive: false })
    // Below the fold for a while: still in full.
    vi.advanceTimersByTime(8000)
    await frames()
    expect(toggle(w).exists()).toBe(false)
    seen!([{ isIntersecting: true } as IntersectionObserverEntry], {} as IntersectionObserver)
    vi.advanceTimersByTime(4000)
    await frames()
    expect(toggle(w).exists()).toBe(false)
    vi.advanceTimersByTime(1000)
    await frames()
    expect(toggle(w).exists()).toBe(true)
  })

  it('keeps a tap on the credit from reaching the card that holds the map', async () => {
    const w = await mount({ pins: [pin()], interactive: false })
    vi.advanceTimersByTime(5000)
    await frames()
    const host = vi.fn()
    document.body.addEventListener('click', host)
    await toggle(w).trigger('click')
    document.body.removeEventListener('click', host)
    expect(host).not.toHaveBeenCalled()
    expect(visible(w)).toBe(true)
  })

  it('folds as soon as someone moves the map', async () => {
    reducedMotion()
    const w = await mount({ pins: [pin()] })
    expect(toggle(w).exists()).toBe(false)
    w.find('.nd-map-viewport').element.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))
    await frames()
    expect(toggle(w).exists()).toBe(true)
    expect(visible(w)).toBe(false)
  })
})

describe('LocationMap numbered pins that would overlap', () => {
  const sameAddress = [
    pin({ id: 'a', label: 'Leaking tap', order: 1 }),
    pin({ id: 'b', label: 'Hot water', order: 2 }),
  ]

  const fanned = (w: VueWrapper, id: string) => {
    const mark = w.findAll('[data-map-pin]').find((m) => m.find('[aria-label]').attributes('aria-label') === 'location-map-pin-numbered' && m.find('.nd-map-order').text() === id)!
    const t = TRANSLATE.exec((mark.find('.nd-map-fan').element as HTMLElement).style.transform)
    return t ? { x: Number(t[1]), y: Number(t[2]), leader: mark.find('[data-testid="location-map-leader"]').exists() } : null
  }

  it('fans two jobs at one address apart in order, each with a leader to the address', async () => {
    const w = await mount({ pins: sameAddress, zoom: 16 })
    const one = fanned(w, '1')!
    const two = fanned(w, '2')!
    expect(one.x).toBeLessThan(0)
    expect(two.x).toBeGreaterThan(0)
    expect(two.x - one.x).toBeGreaterThanOrEqual(28)
    expect(one.leader && two.leader).toBe(true)
  })

  it('leaves numbered pins with room where they are', async () => {
    const apart = [pin({ id: 'a', order: 1 }), pin({ id: 'b', order: 2, lon: 144.99 })]
    const w = await mount({ pins: apart, zoom: 16 })
    expect(fanned(w, '1')).toBeNull()
    expect(fanned(w, '2')).toBeNull()
    expect(w.find('[data-testid="location-map-leader"]').exists()).toBe(false)
  })

  it('keeps each name readable when tiles fail', async () => {
    sizedLabels()
    const w = await mount({ pins: sameAddress, zoom: 16 })
    await failTiles()
    const boxes = w.findAll('.nd-map-label').map((l) => labelBox(l.element as HTMLElement))
    expect(boxes).toHaveLength(2)
    expect(boxes.every((b) => b !== null)).toBe(true)
    const [a, b] = boxes as Array<NonNullable<(typeof boxes)[number]>>
    expect(a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y).toBe(false)
  })

  it('never moves a pin someone can drag', async () => {
    const w = await mount({ pins: [pin({ id: 'a', order: 1, draggable: true }), pin({ id: 'b', order: 2 })], zoom: 16 })
    expect(w.find('[data-fanned]').exists()).toBe(false)
  })
})
