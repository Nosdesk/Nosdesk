<!--
A map drawn from SVG tiles, with pins in the app's own DOM.

One component for every place a map shows: a static map in a card, a
single pin under an address or on a ticket, many pins in Places with
clusters, selection and hover linked to a list, numbered pins for My day,
a pin someone drags, and a fixed centre pin the map moves under (Drop a
pin, Move pin). It fills its container; give the container a size.

One mark per meaning: a solid pin is exact, a hollow pin matched only the
street or wasn't confirmed, and a shaded circle with no pin is a town.
Marks are a strong neutral; the accent means selected and nothing else.
Anything approximate also says so in words, with its reason, since a wrong
pin that looks exact is the failure this exists to prevent. A host that
says why beside the address can turn that chip off; the mark still shows it.

Numbered pins never cluster. Where two would cover each other's number they
fan apart a little, each with a thin leader back to its true point.

The selected pin's name sits beside it, tucked in clear of the zoom buttons
and other marks, or, with no room beside it, in a bar inside the top edge.

Embedded maps are cooperative by default: the page keeps the wheel and
one finger, and the map takes Ctrl or Cmd with the wheel, a pinch, or two
fingers. Places turns that off.

The credit sits in the bottom corner. Where it won't fit on one line (a
narrow card, larger text) it shows in full first, then folds into a ©
button once it has been on screen for five seconds or someone uses the map,
as OpenStreetMap's attribution guidelines allow; a tap or keyboard focus
opens it again. It ends with a link to the credits page, which carries the
licences in full and every address pack's notice. No prop hides it.

When the tile host can't be reached, the pins stay on a plain surface in
the map's land colour, a line at the foot gives the address and Open in
Maps (a card that shows both itself turns the line off), and the map
quietly tries again. Nothing around it breaks.

Web and mobile share it: the mobile app runs this frontend. The maths is
in `@nosdesk/core/utils/mapTiles`; the gestures are in `mapEngine.ts`.
-->
<script setup lang="ts">
import { computed, inject, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useId, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { routerKey } from 'vue-router'

import IconButton from '@/components/common/IconButton.vue'
import LinkButton from '@/components/common/LinkButton.vue'
import { openExternalUrl } from '@/platform'
import { useThemeStore } from '@/stores/theme'
import {
  DEFAULT_TILE_SOURCE,
  LANDCOVER_MAX_ZOOM,
  approximateReason,
  clusterPoints,
  fanOut,
  fitBounds,
  landColour,
  markerKind,
  openInMapsUrl,
  project,
  resolvePalette,
  tileUrl,
  unproject,
  withArchiveVersion,
  worldSize,
  zoomForPrecision,
  type LatLon,
  type MarkerKind,
  type TileKind,
  type TileSource,
} from '@nosdesk/core/utils/mapTiles'
import { MapEngine, type MapBounds, type MapStatus, type MapView } from './mapEngine'
import { markBox, placeLabel, type Box, type MarkShape } from './mapLabels'
// The credit's wording, a legal constant (M8), shared with the credits page.
import { ESA_CREDIT, OSM_COPYRIGHT_URL, OSM_CREDIT, PROTOMAPS_CREDIT, PROTOMAPS_URL } from './mapCredits'
import { mapPalette } from './mapPalette'
import type { MapPin } from './types'

interface Props {
  pins?: MapPin[]
  /** The selected pin's id (`v-model:selected`). */
  selected?: string | null
  /** The pin a linked list is pointing at (`v-model:highlighted`). The map
   *  sets it while the pointer is over a pin, and lifts the pin it names
   *  (or the cluster that holds it, with the pin's name beside it). */
  highlighted?: string | null
  /** Pins can be chosen with a click, a tap, or Enter. */
  selectable?: boolean
  /** Pins close together at the current zoom merge into a circle with a
   *  count, which splits as you zoom in. */
  cluster?: boolean
  /** False for a map in a card: no gestures, keys or controls, so the page
   *  scrolls over it and a tap goes to whatever holds it. */
  interactive?: boolean
  /** Drop a pin and Move pin: a pin fixed at the centre, with the map moving
   *  under it. The centre is emitted at rest; confirming is the caller's. */
  centerPin?: boolean
  /** Where to look when there are no pins (with `centerPin`, where the pin
   *  starts). */
  center?: LatLon | null
  /** The opening zoom. By default the map fits its pins. */
  zoom?: number | null
  /** Where tiles come from. Defaults to the production service. `null`
   *  draws no map at all: a panel with the address and Open in Maps. */
  tileSource?: TileSource | null
  /** The server's `tile_archive_version`, when it sends one. Overrides the
   *  version of a production-shape source; the spike has none. */
  tileVersion?: string | null
  /** The map's accessible name. */
  label?: string
  /** The address for the foot line when tiles fail, and for Open in Maps.
   *  Defaults to the selected or only pin's address, then its label. */
  address?: string | null
  /** For a map inside a scrolling page, the default: a plain wheel and one
   *  finger scroll the page; Ctrl or Cmd with the wheel, a trackpad pinch,
   *  or two fingers move the map. Places, where the map is the page, sets
   *  it false. */
  cooperative?: boolean
  /** Pixels at the foot covered by something else (a phone sheet), so the
   *  attribution and the foot line sit above it. */
  insetBottom?: number
  /** The line at the foot when tiles fail, with the address and Open in
   *  Maps. A card that shows both itself turns it off; the pins stay on the
   *  land colour either way. */
  fallbackFoot?: boolean
  /** The chip that says the pin in focus is approximate, and why. A host
   *  that says so beside the address turns it off; the hollow pin or town
   *  circle still shows the precision, and the pin's name still says it. */
  approximateChip?: boolean
  minZoom?: number
  maxZoom?: number
}

const props = withDefaults(defineProps<Props>(), {
  pins: () => [],
  selected: null,
  highlighted: null,
  selectable: false,
  cluster: true,
  interactive: true,
  centerPin: false,
  center: null,
  zoom: null,
  tileSource: () => DEFAULT_TILE_SOURCE,
  tileVersion: null,
  label: undefined,
  address: null,
  cooperative: true,
  insetBottom: 0,
  fallbackFoot: true,
  approximateChip: true,
  minZoom: 2,
  maxZoom: 18,
})

const emit = defineEmits<{
  'update:selected': [id: string | null]
  'update:highlighted': [id: string | null]
  /** Someone moved a draggable pin: on release of a drag, or on each arrow key. */
  move: [pin: { id: string; lat: number; lon: number }]
  /** With `centerPin`: the point under the pin, each time the map comes to rest. */
  center: [point: LatLon]
  /** The map came to rest after moving. */
  view: [view: MapView & { bounds: MapBounds }]
  status: [status: MapStatus]
}>()

const { $t: t } = useFluent()
const theme = useThemeStore()
const hintId = useId()

/** Pins closer than this, in pixels, join a cluster. */
const CLUSTER_RADIUS = 36

/** OpenStreetMap's attribution guidelines let a credit fold away after five
 *  seconds or on map interaction, if it can be opened again from the corner. */
const CREDIT_SHOWN_MS = 5000


/** The credits page: OpenStreetMap's licence in full, the tiles, and every
 *  address pack's notice. Every map's credit links to it. */
const CREDITS_ROUTE = 'place-credits'
const CREDITS_PATH = '/places/credits'

// Optional: a map mounted outside the app (a spec, the demo page) has no
// router and links to the plain path.
const router = inject(routerKey, null)

/** The credits page in the workspace the map is shown in. */
function creditsTarget(): { name: string; params: Record<string, string> } {
  const slug = router?.currentRoute.value.params.workspace
  return { name: CREDITS_ROUTE, params: typeof slug === 'string' && slug ? { workspace: slug } : {} }
}

const creditsHref = computed(() => {
  if (!router) return CREDITS_PATH
  try {
    return router.resolve(creditsTarget()).href
  } catch {
    return CREDITS_PATH
  }
})

const mapRoot = ref<HTMLElement | null>(null)
/** Inside a dialog (Move pin, the place picker), the credits open in a new
 *  tab, so a choice half made there isn't lost by leaving the page. */
const inDialog = ref(false)

/** In the app, open the credits page without reloading; a modified click
 *  (a new tab) is the browser's, and so is one from inside a dialog. */
function openCredits(ev: MouseEvent): void {
  if (!router || inDialog.value || ev.button !== 0 || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) return
  ev.preventDefault()
  router.push(creditsTarget()).catch(() => undefined)
}

const viewport = ref<HTMLElement | null>(null)
const baseStage = ref<HTMLElement | null>(null)
const labelStage = ref<HTMLElement | null>(null)
// Overlays measured by the resize observer, outside any frame, so names
// keep clear of them at any text size.
const footEl = ref<HTMLElement | null>(null)
const controlsEl = ref<HTMLElement | null>(null)
const chipEl = ref<HTMLElement | null>(null)
const creditMeasure = ref<HTMLElement | null>(null)
const creditToggle = ref<HTMLElement | null>(null)
const creditEl = ref<HTMLElement | null>(null)
const engine = shallowRef<MapEngine | null>(null)
const status = ref<MapStatus>('loading')
const dataZoom = ref<number | null>(null)
const clusterZoom = ref<number | null>(null)
const moving = ref(false)
const hint = ref<'wheel' | 'touch' | null>(null)
let hintTimer: ReturnType<typeof setTimeout> | null = null
let resizeObserver: ResizeObserver | null = null
let placed = false

// ---- Tiles and colour -------------------------------------------------------

const dark = computed(() => theme.effectiveTheme.meta.isDark)
const source = computed<TileSource | null>(() =>
  props.tileSource ? withArchiveVersion(props.tileSource, props.tileVersion) : null,
)
const palette = computed(() =>
  source.value ? resolvePalette(source.value, mapPalette(theme.effectiveTheme), dark.value) : 'light',
)
const land = computed(() => landColour(palette.value))
/** Changes only when a tile URL would, so a parent passing a fresh source
 *  object on each render doesn't reload every tile. */
const tileKey = computed(() => {
  const s = source.value
  return s ? `${s.scheme}|${s.base}|${s.scheme === 'versioned' ? s.version : ''}|${palette.value}` : ''
})

function makeTileUrl(): (z: number, x: number, y: number, kind: TileKind) => string {
  const s = source.value ?? DEFAULT_TILE_SOURCE
  const p = palette.value
  const d = dark.value
  return (z, x, y, kind) => tileUrl(s, p, d, z, x, y, kind)
}

const unavailable = computed(() => status.value === 'unavailable')
/** The address line at the foot, while tiles fail and the host wants it. */
const showFoot = computed(() => unavailable.value && props.fallbackFoot)
const noTiles = computed(() => source.value === null)
const mapLabel = computed(() => props.label ?? t('location-map-label'))
const showLandcoverCredit = computed(() => dataZoom.value !== null && dataZoom.value <= LANDCOVER_MAX_ZOOM)

// ---- Credit -----------------------------------------------------------------

const creditId = `${hintId}-credit`
/** The full credit's width on one line, and the map's width. */
const creditWidth = ref(0)
const mapWidth = ref(0)
/** True once the credit has been seen: five seconds on, or the map used. */
const creditSettled = ref(false)
/** Opened with a tap or click on the © button. */
const creditOpen = ref(false)
/** Keyboard focus is inside the credit. */
const creditFocus = ref(false)
let creditPointer = false
let creditTimer: ReturnType<typeof setTimeout> | null = null
let creditSeen: IntersectionObserver | null = null

/** Folded into a © button: the credit won't fit on one line, and has been
 *  shown in full first. */
const creditCompact = computed(
  () => creditSettled.value && creditWidth.value > 0 && mapWidth.value > 0 && creditWidth.value > mapWidth.value - 16,
)
const creditShown = computed(() => !creditCompact.value || creditOpen.value || creditFocus.value)

function settleCredit(): void {
  creditSettled.value = true
  creditOpen.value = false
}

/** The five seconds start once the credit is on screen, not when a map
 *  mounts below the fold or in a sheet that isn't open yet. */
function watchCreditSeen(el: HTMLElement | null): void {
  creditSeen?.disconnect()
  creditSeen = null
  if (!el || creditSettled.value || creditTimer) return
  if (typeof IntersectionObserver === 'undefined') {
    creditTimer = setTimeout(settleCredit, CREDIT_SHOWN_MS)
    return
  }
  creditSeen = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return
      creditSeen?.disconnect()
      creditSeen = null
      creditTimer = setTimeout(settleCredit, CREDIT_SHOWN_MS)
    },
    { threshold: 0.5 },
  )
  creditSeen.observe(el)
}

/** A press on the © button shows the credit or folds it, whichever it isn't. */
function toggleCredit(): void {
  const open = !creditShown.value
  creditPointer = false
  creditFocus.value = false
  creditOpen.value = open
}

function onCreditPointerDown(): void {
  creditPointer = true
}

/** Keyboard focus opens the credit; focus from a press leaves it to the press. */
function onCreditFocusIn(): void {
  if (!creditPointer) creditFocus.value = true
  creditPointer = false
}

function onCreditFocusOut(ev: FocusEvent): void {
  const into = ev.relatedTarget
  if (!(into instanceof Node && (ev.currentTarget as HTMLElement).contains(into))) creditFocus.value = false
}

function onCreditEscape(): void {
  if (!creditCompact.value) return
  creditOpen.value = false
  creditFocus.value = false
  const toggle = creditToggle.value
  if (toggle && document.activeElement !== toggle) {
    // Back to the button, without its focus opening the credit again.
    creditPointer = true
    toggle.focus()
  }
}

// ---- Pins -------------------------------------------------------------------

// A pin being dragged is drawn where the pointer is until the parent takes
// the new position (or doesn't, and it springs back).
const dragging = ref<{ id: string; lat: number; lon: number } | null>(null)

const shownPins = computed<MapPin[]>(() => {
  const d = dragging.value
  return props.pins.map((p) => (d && p.id === d.id ? { ...p, lat: d.lat, lon: d.lon } : p))
})

interface ClusterMark {
  key: string
  ids: string[]
  center: LatLon
  /** The name of the member a linked list is pointing at, shown beside it. */
  hoverLabel: string | null
}

const hasOrder = (p: MapPin) => p.order !== null && p.order !== undefined

/** What's drawn: pins on their own, and clusters. The selected pin, a
 *  draggable one and numbered ones never join a cluster, so they stay
 *  where you can see them. */
const marks = computed<{ singles: MapPin[]; clusters: ClusterMark[] }>(() => {
  const pins = shownPins.value
  const z = clusterZoom.value
  if (!props.cluster || pins.length < 2 || z === null) return { singles: ordered(pins), clusters: [] }
  const alone = (p: MapPin) => p.id === props.selected || !!p.draggable || hasOrder(p)
  const byId = new Map(pins.map((p) => [p.id, p]))
  const singles = pins.filter(alone)
  const clusters: ClusterMark[] = []
  for (const c of clusterPoints(pins.filter((p) => !alone(p)), z, CLUSTER_RADIUS)) {
    if (c.ids.length === 1) singles.push(byId.get(c.ids[0])!)
    else {
      const hovered = props.highlighted && c.ids.includes(props.highlighted) ? byId.get(props.highlighted) : null
      clusters.push({ key: `c:${c.ids[0]}:${c.ids.length}`, ids: c.ids, center: c.center, hoverLabel: hovered?.label ?? null })
    }
  }
  return { singles: ordered(singles), clusters }
})

/** The selected pin draws last, above the others. */
function ordered(pins: MapPin[]): MapPin[] {
  const id = props.selected
  return id ? [...pins.filter((p) => p.id !== id), ...pins.filter((p) => p.id === id)] : pins
}

const focusPin = computed<MapPin | null>(() => {
  if (props.selected) return props.pins.find((p) => p.id === props.selected) ?? null
  return props.pins.length === 1 ? props.pins[0] : null
})

const quality = (p: MapPin) => ({ precision: p.precision, placeConfirmed: p.placeConfirmed, source: p.source })
const kindOf = (p: MapPin): MarkerKind => markerKind(quality(p))

const focusReason = computed(() =>
  focusPin.value && !props.centerPin ? approximateReason(quality(focusPin.value)) : null,
)
const showChip = computed(() => focusReason.value !== null && props.approximateChip)

/** Numbered pins never cluster, so where two would cover each other's
 *  number at this zoom they move apart a little. Worked out per whole zoom,
 *  like clusters, and drawn by an inner wrapper, so a frame still only
 *  moves each mark to its true point. */
const fan = computed<Map<string, { x: number; y: number }>>(() => {
  const z = clusterZoom.value
  const numbered = shownPins.value.filter((p) => hasOrder(p) && !p.draggable)
  if (z === null || numbered.length < 2) return new Map()
  return fanOut(
    numbered.map((p) => ({ id: p.id, lat: p.lat, lon: p.lon, shape: kindOf(p) === 'area' ? ('area' as const) : ('pin' as const) })),
    z,
  )
})

function fanStyle(id: string): Record<string, string> | undefined {
  const o = fan.value.get(id)
  return o ? { transform: `translate(${o.x}px,${o.y}px)` } : undefined
}

/** A thin line from the true point to the moved mark: to a pin's tip, or to
 *  a town circle's edge. */
function leaderStyle(pin: MapPin): Record<string, string> | undefined {
  const o = fan.value.get(pin.id)
  if (!o) return undefined
  const area = kindOf(pin) === 'area'
  const x = o.x
  const y = area ? o.y : o.y - 5
  const len = Math.hypot(x, y) - (area ? 28 : 0)
  if (len < 2) return undefined
  return { width: `${len.toFixed(1)}px`, transform: `rotate(${Math.atan2(y, x).toFixed(4)}rad)` }
}

const reasonText = computed(() => {
  const p = focusPin.value
  switch (focusReason.value) {
    case 'street':
      return t('location-map-approximate-street')
    case 'locality':
      return p?.locality
        ? t('location-map-approximate-locality', { place: p.locality })
        : t('location-map-approximate-town')
    case 'place':
      return t('location-map-approximate-place')
    case 'unknown':
      return t('location-map-approximate-unknown')
    default:
      return ''
  }
})

function pinName(p: MapPin): string {
  const place = approximateReason(quality(p)) ? t('location-map-pin-approximate', { label: p.label }) : p.label
  const name = p.suggested ? t('location-map-pin-suggested', { name: place }) : place
  return hasOrder(p) ? t('location-map-pin-numbered', { order: p.order!, name }) : name
}

/** A selected pin carries its name. With no tiles, every pin does, so where
 *  they sit against each other still reads. */
function showLabel(p: MapPin): boolean {
  if (props.selectable && p.id === props.selected) return true
  return unavailable.value && props.pins.length > 1
}

/** Which name keeps its place when two would overlap: the selected pin's,
 *  then the one a list points at, then the pins in the order given. */
function labelPriority(p: MapPin): number {
  if (p.id === props.selected) return 0
  if (p.id === props.highlighted) return 1
  return 2 + props.pins.findIndex((q) => q.id === p.id)
}

// ---- Open in Maps -----------------------------------------------------------

const fallbackAddress = computed(() => props.address ?? focusPin.value?.address ?? focusPin.value?.label ?? '')
const mapsUrl = computed(() => {
  const p = focusPin.value
  const point = p ?? props.center
  if (!point) return null
  const apple = typeof navigator !== 'undefined' && /iPhone|iPad|iPod|Macintosh/.test(navigator.userAgent)
  const approximate = p ? approximateReason(quality(p)) !== null : false
  // Only real address text goes as a query: a label can be a site's name,
  // which the maps app would look up as something else.
  const text = props.address ?? p?.address ?? ''
  return openInMapsUrl(point, approximate ? text : text || p?.label || '', apple ? 'apple' : 'google', approximate)
})

function openMaps(): void {
  if (mapsUrl.value) void openExternalUrl(mapsUrl.value)
}

// ---- Placing marks and names ------------------------------------------------

const markEls = new Map<string, { el: HTMLElement; at: LatLon; shape: MarkShape }>()

interface LabelEntry {
  el: HTMLElement
  /** Measured when the name is drawn, never inside a frame. */
  w: number
  h: number
  /** The mark it sits beside: a pin's head, a town circle, or a cluster. */
  shape: MarkShape
  priority: number
  /** The selected pin's name: with no room beside the pin, it goes in a
   *  bar inside the map's top edge rather than out of sight. */
  bar: boolean
  /** The last placement written, so a frame writes only what changed. */
  last: string
}

interface Size {
  w: number
  h: number
}

/** The overlays' sizes, from the resize observer. Read in frames, written
 *  only outside them. */
const overlay: { foot: number | null; controls: Size | null; chip: Size | null } = {
  foot: null,
  controls: null,
  chip: null,
}

/** Room the name bar's dot takes beside the name. */
const BAR_DOT = 10
/** The least of a name worth showing when it has to be cut short. */
const MIN_NAME = 96

const labelEls = new Map<string, LabelEntry>()

function setTransform(el: HTMLElement, at: LatLon): void {
  const e = engine.value
  if (!e) return
  const s = e.toScreen(at)
  el.style.transform = `translate3d(${Math.round(s.x)}px,${Math.round(s.y)}px,0)`
}

/** Registers a mark and places it at once, so a new pin never shows a frame
 *  in the corner before the engine's next frame moves it. */
function markRef(key: string, at: LatLon, shape: MarkShape) {
  return (el: unknown) => {
    if (el instanceof HTMLElement) {
      markEls.set(key, { el, at, shape })
      setTransform(el, at)
      layoutLabels()
    } else markEls.delete(key)
  }
}

function labelRef(key: string, shape: MarkShape, priority: number, bar = false) {
  return (el: unknown) => {
    if (el instanceof HTMLElement) {
      // Measured at its own size, not as the bar it may last have been.
      el.classList.remove('nd-map-label-bar')
      el.style.maxWidth = ''
      labelEls.set(key, { el, w: el.offsetWidth, h: el.offsetHeight, shape, priority, bar, last: '' })
      layoutLabels()
    } else labelEls.delete(key)
  }
}

/** The zoom buttons' box in the top right corner. */
function controlsBox(width: number): Box {
  const c = overlay.controls ?? { w: 40, h: 68 }
  return [width - 8 - c.w, 8, c.w, c.h]
}

/** The Approximate chip's box in the top left corner, while it shows. */
function chipBox(): Box | null {
  const c = overlay.chip
  return showChip.value && c ? [8, 8, c.w, c.h] : null
}

/** Where a mark's point is drawn, a fanned pin's offset included. Rounded
 *  as the frame rounds it. */
function anchorOf(e: MapEngine, key: string, at: LatLon): { x: number; y: number } {
  const s = e.toScreen(at)
  const o = fan.value.get(key)
  return { x: Math.round(s.x) + (o?.x ?? 0), y: Math.round(s.y) + (o?.y ?? 0) }
}

/**
 * Names go where they fit inside the map and clear of each other, in
 * priority order; one with nowhere to go is hidden until there's room,
 * except the selected pin's, which takes a bar inside the top edge while
 * its pin is in view. Runs in the engine's frame and only writes.
 */
function layoutLabels(): void {
  const e = engine.value
  if (!e || !labelEls.size) return
  const { width: W, height: H } = e.size
  const foot = overlay.foot ?? (showFoot.value ? 72 : 20)
  const area = { width: W, bottom: H - props.insetBottom - foot - 4 }
  const taken: Box[] = []
  if (props.interactive) taken.push(controlsBox(W))
  const chip = chipBox()
  if (chip) taken.push(chip)
  // Every mark is in the way of every name but its own.
  const anchors = new Map<string, { x: number; y: number }>()
  const boxes: Array<[string, Box]> = []
  for (const [key, m] of markEls) {
    const p = anchorOf(e, key, m.at)
    anchors.set(key, p)
    const [dx, dy, w, h] = markBox(m.shape)
    boxes.push([key, [p.x + dx, p.y + dy, w, h]])
  }
  const order = [...labelEls.entries()].sort((a, b) => a[1].priority - b[1].priority)
  for (const [key, l] of order) {
    const p = anchors.get(key)
    if (!p) continue
    const others = boxes.filter(([k]) => k !== key).map(([, b]) => b)
    // Other names may be cut short to fit; the selected one reads in full,
    // in the bar if need be.
    const spot = placeLabel(p, l.w, l.h, l.shape, area, taken, others, l.bar ? l.w : Math.min(l.w, MIN_NAME))
    let at: [number, number] | null = spot ? [spot.dx, spot.dy] : null
    let width = spot && spot.w < l.w ? spot.w : 0
    let bar = false
    if (!at && l.bar && p.x >= 0 && p.x <= W && p.y >= 0 && p.y <= H) {
      // Under the chip, left of the zoom buttons.
      const top = chip ? chip[1] + chip[3] + 4 : 8
      width = Math.max(48, W - 16 - (props.interactive ? controlsBox(W)[2] + 8 : 0))
      at = [8 - p.x, top - p.y]
      bar = true
    }
    if (at) taken.push([p.x + at[0], p.y + at[1], bar ? Math.min(l.w + BAR_DOT, width) : width || l.w, l.h])
    const next = at ? `${at[0]},${at[1]},${width},${bar}` : 'hidden'
    if (next === l.last) continue
    l.last = next
    if (at) {
      l.el.style.transform = `translate(${at[0]}px,${at[1]}px)`
      l.el.style.visibility = ''
      l.el.style.maxWidth = width ? `${width}px` : ''
      l.el.classList.toggle('nd-map-label-bar', bar)
    } else l.el.style.visibility = 'hidden'
  }
}

/** Runs inside the engine's frame: writes transforms, reads nothing. */
function placeMarks(): void {
  const e = engine.value
  if (!e) return
  for (const { el, at } of markEls.values()) setTransform(el, at)
  layoutLabels()
  if (e.dataZoom !== dataZoom.value) dataZoom.value = e.dataZoom
  const z = Math.round(e.zoom)
  if (z !== clusterZoom.value) clusterZoom.value = z
}

// ---- Fitting ----------------------------------------------------------------

function fit(animate = false): void {
  const e = engine.value
  if (!e) return
  const { width, height } = e.size
  if (!width || !height) return
  const pins = props.pins
  if (props.centerPin && props.center) {
    e.setView(props.center, props.zoom ?? 17, animate)
  } else if (pins.length) {
    // The foot holds the attribution, and the address line when tiles
    // fail, so pins fit in the space above it. The line is measured (read
    // here, never in a frame); a credit that wraps folds away soon, so it
    // counts as one line.
    const foot = showFoot.value ? footEl.value?.offsetHeight || 72 : 20
    const reserve = Math.min(height / 3, props.insetBottom + foot)
    const single = pins.length === 1 ? zoomForPrecision(quality(pins[0])) : 16
    const f = fitBounds(pins, width, height - reserve, {
      padding: 48,
      minZoom: props.minZoom,
      maxZoom: props.maxZoom,
      singleZoom: props.zoom ?? single,
    })
    if (f) {
      const zoom = props.zoom ?? f.zoom
      const w = project(f.center)
      e.setView(unproject({ x: w.x, y: w.y + reserve / 2 / worldSize(zoom) }), zoom, animate)
    }
  } else if (props.center) {
    e.setView(props.center, props.zoom ?? 12, animate)
  } else {
    e.setView({ lat: 20, lon: 0 }, props.minZoom, animate)
  }
  placed = true
  // Marks registered before the engine had a view; place them now rather
  // than leave them in the corner for a frame.
  placeMarks()
  if (props.centerPin) emit('center', e.view.center)
}

/** Where each pin was when the map last looked, to tell a new or moved pin
 *  from the same pins handed over again in a fresh array. */
let known = new Map<string, string>()
const where = (p: MapPin) => `${p.lat},${p.lon}`

/** Pins changed: look again only if a new or moved pin is out of view. The
 *  same pins passed again leave the view alone, and a pin someone just
 *  dragged stays in view, so the map doesn't jump under them. */
function refitIfHidden(): void {
  const e = engine.value
  const before = known
  known = new Map(props.pins.map((p) => [p.id, where(p)]))
  if (!e || !placed || props.centerPin) return
  const changed = props.pins.filter((p) => before.get(p.id) !== where(p))
  if (changed.some((p) => !e.contains(p, 24))) fit(true)
}

/** A cluster opens onto its members; if they can't be told apart any
 *  closer, one more level is all there is. */
function openCluster(c: ClusterMark): void {
  const e = engine.value
  if (!e || !props.interactive) return
  const members = props.pins.filter((p) => c.ids.includes(p.id))
  const { width, height } = e.size
  const now = Math.round(e.zoom)
  const f = fitBounds(members, width, height, {
    padding: 64,
    minZoom: props.minZoom,
    maxZoom: props.maxZoom,
    singleZoom: props.maxZoom,
  })
  const z = f && f.zoom > now ? f.zoom : Math.min(now + 1, props.maxZoom)
  e.setView(f?.center ?? c.center, z, true, true)
}

// ---- Pointer and keys on pins -----------------------------------------------

let drag: { id: string; pointerId: number; dx: number; dy: number; left: number; top: number } | null = null

function onPinPointerDown(pin: MapPin, ev: PointerEvent): void {
  if (!pin.draggable || !props.interactive || (ev.pointerType === 'mouse' && ev.button !== 0)) return
  const e = engine.value
  const v = viewport.value
  if (!e || !v) return
  // The pin takes this pointer, so the map doesn't pan under it.
  ev.stopPropagation()
  ev.preventDefault()
  const r = v.getBoundingClientRect()
  const at = e.toScreen(pin)
  drag = {
    id: pin.id,
    pointerId: ev.pointerId,
    dx: ev.clientX - r.left - at.x,
    dy: ev.clientY - r.top - at.y,
    left: r.left,
    top: r.top,
  }
  ;(ev.currentTarget as HTMLElement).setPointerCapture?.(ev.pointerId)
  dragging.value = { id: pin.id, lat: pin.lat, lon: pin.lon }
}

function onPinPointerMove(ev: PointerEvent): void {
  const e = engine.value
  if (!drag || ev.pointerId !== drag.pointerId || !e) return
  const p = e.toLatLon(ev.clientX - drag.left - drag.dx, ev.clientY - drag.top - drag.dy)
  dragging.value = { id: drag.id, lat: p.lat, lon: p.lon }
}

function onPinPointerUp(ev: PointerEvent): void {
  if (!drag || ev.pointerId !== drag.pointerId) return
  const d = dragging.value
  drag = null
  dragging.value = null
  if (d && ev.type === 'pointerup') emit('move', d)
}

const PIN_KEY_STEP = 8

function onPinKeyDown(pin: MapPin, ev: KeyboardEvent): void {
  if (ev.key === 'Escape' && props.selectable && props.selected) {
    emit('update:selected', null)
    return
  }
  if (!pin.draggable || ev.ctrlKey || ev.metaKey || ev.altKey) return
  const step = ev.shiftKey ? PIN_KEY_STEP * 4 : PIN_KEY_STEP
  const delta: Record<string, [number, number]> = {
    ArrowLeft: [-step, 0],
    ArrowRight: [step, 0],
    ArrowUp: [0, -step],
    ArrowDown: [0, step],
  }
  const d = delta[ev.key]
  const e = engine.value
  if (!d || !e) return
  ev.preventDefault()
  const at = e.toScreen(pin)
  const p = e.toLatLon(at.x + d[0], at.y + d[1])
  emit('move', { id: pin.id, lat: p.lat, lon: p.lon })
}

function onPinClick(pin: MapPin): void {
  if (props.selectable && props.interactive) emit('update:selected', pin.id)
}

/** The pin under the pointer, as last reported: compared with what was
 *  sent, not with the prop, so leaving a pin is reported even when the
 *  parent doesn't bind `highlighted`. */
let hovered: string | null = null

function hover(id: string | null): void {
  if (!props.interactive || id === hovered) return
  hovered = id
  emit('update:highlighted', id)
}

// ---- Engine lifecycle -------------------------------------------------------

function onTap(target: EventTarget | null): void {
  settleCredit()
  if (!props.selectable || !props.selected) return
  if (target instanceof Element && target.closest('[data-map-pin]')) return
  emit('update:selected', null)
}

function showHint(kind: 'wheel' | 'touch'): void {
  hint.value = kind
  if (hintTimer) clearTimeout(hintTimer)
  hintTimer = setTimeout(() => (hint.value = null), 1600)
}

const wheelKey = computed(() =>
  typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘' : 'Ctrl',
)

function start(): void {
  const v = viewport.value
  if (!v || !baseStage.value || !labelStage.value || engine.value) return
  placed = false
  const reduced =
    typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  const e = new MapEngine({
    viewport: v,
    baseStage: baseStage.value,
    labelStage: labelStage.value,
    tileUrl: makeTileUrl(),
    minZoom: props.minZoom,
    maxZoom: props.maxZoom,
    cooperative: props.cooperative,
    interactive: props.interactive,
    reducedMotion: reduced,
    onFrame: placeMarks,
    onStatus: (s) => {
      status.value = s
      emit('status', s)
      // The address line now takes the foot; fit the pins above it.
      if (s === 'unavailable' && props.fallbackFoot && !e.userMoved) void nextTick(() => fit())
    },
    onRest: (view) => {
      emit('view', { ...view, bounds: e.bounds })
      if (props.centerPin) emit('center', view.center)
      if (e.userMoved) settleCredit()
    },
    onMotion: (m) => (moving.value = m),
    onWheelPassed: () => showHint('wheel'),
    onTouchPassed: () => showHint('touch'),
    onTap,
  })
  engine.value = e
  known = new Map(props.pins.map((p) => [p.id, where(p)]))
  resizeObserver = new ResizeObserver((entries) => {
    let r: DOMRectReadOnly | null = null
    for (const entry of entries) {
      if (entry.target === v) r = entry.contentRect
      else measured(entry)
    }
    if (!r) {
      // An overlay changed size: place the names again.
      e.invalidate()
      return
    }
    mapWidth.value = r.width
    e.setSize(r.width, r.height)
    // The first real size places the map; later ones keep the view once
    // the person has moved it.
    if (!placed || !e.userMoved) fit()
  })
  resizeObserver.observe(v)
  for (const el of [footEl.value, creditMeasure.value, controlsEl.value, chipEl.value]) {
    if (el) resizeObserver.observe(el)
  }
}

function boxSize(entry: ResizeObserverEntry): Size {
  const b = entry.borderBoxSize?.[0]
  return b ? { w: b.inlineSize, h: b.blockSize } : { w: entry.contentRect.width, h: entry.contentRect.height }
}

/** Keeps an overlay's size for the frames to read. */
function measured(entry: ResizeObserverEntry): void {
  const t = entry.target
  const s = boxSize(entry)
  if (t === footEl.value) overlay.foot = s.h
  else if (t === controlsEl.value) overlay.controls = s
  else if (t === chipEl.value) overlay.chip = s
  else if (t === creditMeasure.value) creditWidth.value = s.w
}

function stop(): void {
  resizeObserver?.disconnect()
  resizeObserver = null
  engine.value?.destroy()
  engine.value = null
  markEls.clear()
  labelEls.clear()
  overlay.foot = overlay.controls = overlay.chip = null
}

function onOnline(): void {
  engine.value?.retry()
}

onMounted(() => {
  inDialog.value = Boolean(mapRoot.value?.closest('[role="dialog"], [role="alertdialog"]'))
  window.addEventListener('online', onOnline)
  start()
})

onBeforeUnmount(() => {
  window.removeEventListener('online', onOnline)
  if (hintTimer) clearTimeout(hintTimer)
  if (creditTimer) clearTimeout(creditTimer)
  creditSeen?.disconnect()
  stop()
})

// The chip comes and goes with the pin in focus; watch its size while it shows.
watch(
  chipEl,
  (el, old) => {
    if (old) resizeObserver?.unobserve(old)
    overlay.chip = null
    if (el) resizeObserver?.observe(el)
    engine.value?.invalidate()
  },
  { flush: 'post' },
)
watch(creditEl, watchCreditSeen, { flush: 'post' })
// Fanned pins moved after a whole zoom changed: place the names again.
watch(fan, () => engine.value?.invalidate(), { flush: 'post' })

watch(noTiles, (none) => {
  if (none) stop()
  else void nextTick(start)
})
watch(tileKey, () => engine.value?.setTileUrl(makeTileUrl()))
// The engine takes its input listeners at start, so a card that becomes a
// full map (or back) starts it again.
watch(
  () => props.interactive,
  () => {
    if (noTiles.value) return
    stop()
    void nextTick(start)
  },
)
watch(
  () => props.cooperative,
  (on) => engine.value?.setCooperative(on),
)
watch(
  () => props.pins,
  () => {
    void nextTick(() => {
      engine.value?.invalidate()
      refitIfHidden()
    })
  },
  { deep: true },
)
// Selecting from a list brings the pin into view if it's out of it.
watch(
  () => props.selected,
  (id) => {
    const e = engine.value
    const pin = id ? props.pins.find((p) => p.id === id) : null
    if (e && pin && !e.contains(pin, 48)) e.setView(pin, Math.max(Math.round(e.zoom), 12), true, true)
  },
)

defineExpose({
  /** Show every pin again. */
  fit: () => fit(true),
  zoomIn: () => engine.value?.zoomIn(),
  zoomOut: () => engine.value?.zoomOut(),
  setView: (center: LatLon, zoom: number) => engine.value?.setView(center, zoom, true, true),
  /** The current centre and zoom, or `null` before the map has a size. */
  view: (): MapView | null => (engine.value && placed ? engine.value.view : null),
})
</script>

<template>
  <div
    ref="mapRoot"
    class="nd-location-map relative isolate h-full w-full overflow-hidden"
    :class="{ 'nd-map-dark': dark, 'nd-map-static': !interactive, 'nd-map-cooperative': cooperative }"
    :style="{ backgroundColor: noTiles ? undefined : land }"
    :data-status="noTiles ? 'off' : status"
  >
    <div
      v-if="noTiles"
      class="flex h-full w-full flex-col items-start justify-center gap-3 bg-surface-alt p-4"
      role="group"
      :aria-label="mapLabel"
      data-testid="location-map-panel"
    >
      <p v-if="fallbackAddress" class="text-sm text-primary">{{ fallbackAddress }}</p>
      <LinkButton v-if="mapsUrl" :href="mapsUrl" variant="secondary" size="sm" @click.prevent="openMaps">
        {{ t('location-map-open-in-maps') }}
      </LinkButton>
    </div>

    <template v-else>
      <div
        ref="viewport"
        class="nd-map-viewport absolute inset-0 outline-none"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'region' : 'img'"
        :aria-label="mapLabel"
        :aria-describedby="interactive ? hintId : undefined"
      >
        <div ref="baseStage" class="nd-map-stage" />
        <div ref="labelStage" class="nd-map-stage" />
        <div class="nd-map-stage">
          <div
            v-for="c in marks.clusters"
            :key="c.key"
            :ref="markRef(c.key, c.center, 'cluster')"
            class="nd-map-pin"
            :class="{ 'nd-map-highlighted': c.hoverLabel !== null }"
            data-map-pin
            data-kind="cluster"
          >
            <component
              :is="interactive ? 'button' : 'span'"
              :type="interactive ? 'button' : undefined"
              class="nd-map-cluster type-fixed text-xs font-semibold"
              :aria-label="t('location-map-cluster', { count: c.ids.length })"
              @click="openCluster(c)"
            >
              {{ c.ids.length }}
            </component>
            <span
              v-if="c.hoverLabel"
              :ref="labelRef(c.key, 'cluster', 1)"
              class="nd-map-label text-xs font-semibold"
              aria-hidden="true"
              data-testid="location-map-cluster-label"
            >
              {{ c.hoverLabel }}
            </span>
          </div>

          <div
            v-for="pin in marks.singles"
            :key="pin.id"
            :ref="markRef(pin.id, pin, kindOf(pin) === 'area' ? 'area' : 'pin')"
            class="nd-map-pin"
            :class="[
              `nd-map-${kindOf(pin)}`,
              {
                'nd-map-suggested': pin.suggested,
                'nd-map-selected': pin.id === selected,
                'nd-map-highlighted': pin.id === highlighted,
                'nd-map-dragging': dragging?.id === pin.id,
              },
            ]"
            data-map-pin
            :data-kind="kindOf(pin)"
          >
            <span
              v-if="leaderStyle(pin)"
              class="nd-map-leader"
              :style="leaderStyle(pin)"
              aria-hidden="true"
              data-testid="location-map-leader"
            />
            <div class="nd-map-fan" :style="fanStyle(pin.id)" :data-fanned="fan.has(pin.id) || undefined">
              <component
                :is="interactive && (selectable || pin.draggable) ? 'button' : 'span'"
                :type="interactive && (selectable || pin.draggable) ? 'button' : undefined"
                :role="interactive && (selectable || pin.draggable) ? undefined : 'img'"
                class="nd-map-hit"
                :class="{ 'nd-map-grab': interactive && pin.draggable }"
                :aria-label="pinName(pin)"
                :aria-pressed="interactive && selectable ? pin.id === selected : undefined"
                :aria-describedby="interactive && pin.draggable ? `${hintId}-pin` : undefined"
                @pointerdown="onPinPointerDown(pin, $event)"
                @pointermove="onPinPointerMove"
                @pointerup="onPinPointerUp"
                @pointercancel="onPinPointerUp"
                @pointerenter="hover(pin.id)"
                @pointerleave="hover(null)"
                @keydown="onPinKeyDown(pin, $event)"
                @click="onPinClick(pin)"
              >
                <span v-if="kindOf(pin) === 'area'" class="nd-map-circle" aria-hidden="true">
                  <span v-if="hasOrder(pin)" class="nd-map-order type-fixed text-2xs font-semibold">{{ pin.order }}</span>
                </span>
                <span v-else class="nd-map-glyph" aria-hidden="true">
                  <svg class="nd-map-marker" viewBox="0 0 28 36">
                    <path class="nd-map-marker-body" d="M14 34.5S25 23.4 25 14A11 11 0 0 0 3 14c0 9.4 11 20.5 11 20.5Z" />
                    <circle v-if="!hasOrder(pin)" class="nd-map-marker-eye" cx="14" cy="14" r="4.25" />
                  </svg>
                  <span v-if="hasOrder(pin)" class="nd-map-order type-fixed text-2xs font-semibold">{{ pin.order }}</span>
                </span>
              </component>
              <span
                v-if="showLabel(pin)"
                :ref="labelRef(pin.id, kindOf(pin) === 'area' ? 'area' : 'pin', labelPriority(pin), selectable && pin.id === selected)"
                class="nd-map-label text-xs font-semibold"
                aria-hidden="true"
              >
                {{ pin.label }}
              </span>
            </div>
          </div>
        </div>
      </div>

      <div v-if="centerPin" class="nd-map-center" :class="{ 'nd-map-lifted': moving }" aria-hidden="true">
        <span class="nd-map-center-shadow" />
        <svg class="nd-map-marker" viewBox="0 0 28 36">
          <path class="nd-map-marker-body" d="M14 34.5S25 23.4 25 14A11 11 0 0 0 3 14c0 9.4 11 20.5 11 20.5Z" />
          <circle class="nd-map-marker-eye" cx="14" cy="14" r="4.25" />
        </svg>
      </div>

      <template v-if="interactive">
        <span :id="hintId" class="sr-only">
          {{ t('location-map-keyboard-hint') }}
          <template v-if="centerPin">{{ t('location-map-center-pin-hint') }}</template>
        </span>
        <span :id="`${hintId}-pin`" class="sr-only">{{ t('location-map-pin-move-hint') }}</span>
      </template>

      <div
        v-if="showChip"
        ref="chipEl"
        class="pointer-events-none absolute left-2 top-2 rounded-md border border-default bg-surface px-2 py-1 text-xs text-primary shadow-sm"
        :class="interactive ? 'max-w-[calc(100%-4.5rem)]' : 'max-w-[calc(100%-1rem)]'"
        data-testid="location-map-approximate"
      >
        {{ reasonText }}
      </div>

      <div
        v-if="interactive"
        ref="controlsEl"
        class="nd-map-controls absolute right-2 top-2 flex flex-col overflow-hidden rounded-md border border-default bg-surface shadow-sm"
      >
        <IconButton :label="t('location-map-zoom-in')" icon="zoomIn" size="sm" tooltip-side="left" @click="engine?.zoomIn()" />
        <IconButton :label="t('location-map-zoom-out')" icon="zoomOut" size="sm" tooltip-side="left" @click="engine?.zoomOut()" />
      </div>

      <div
        v-if="hint"
        class="pointer-events-none absolute inset-x-0 top-1/2 flex -translate-y-1/2 justify-center px-4"
        aria-hidden="true"
        data-testid="location-map-hint"
      >
        <span class="rounded-md bg-surface px-3 py-1.5 text-xs text-primary shadow-sm">
          {{ hint === 'touch' ? t('location-map-touch-hint') : t('location-map-wheel-hint', { key: wheelKey }) }}
        </span>
      </div>

      <div
        ref="footEl"
        class="nd-map-foot pointer-events-none absolute inset-x-0 bottom-0 flex flex-col items-start"
        :style="{ bottom: `${insetBottom}px` }"
      >
        <!-- A tap on the credit is the credit's, not the card's that holds the map. -->
        <div
          ref="creditEl"
          class="nd-map-credit pointer-events-auto flex max-w-full items-start rounded-tr-md bg-surface text-2xs text-secondary"
          data-testid="location-map-credit"
          :data-compact="creditCompact || undefined"
          @focusin="onCreditFocusIn"
          @focusout="onCreditFocusOut"
          @keydown.esc="onCreditEscape"
          @click.stop
        >
          <button
            v-if="creditCompact"
            ref="creditToggle"
            type="button"
            class="nd-map-credit-toggle flex h-6 min-w-6 shrink-0 items-center justify-center rounded-tr-md text-xs"
            :aria-label="t('location-map-credits')"
            :aria-expanded="creditShown"
            :aria-controls="creditId"
            data-testid="location-map-credit-toggle"
            @pointerdown="onCreditPointerDown"
            @click="toggleCredit"
          >
            &copy;
          </button>
          <span v-show="creditShown" :id="creditId" class="py-0.5 pr-1.5" :class="creditCompact ? 'pt-1' : 'pl-1.5'">
            <template v-if="!creditCompact">&copy; </template>
            <a :href="OSM_COPYRIGHT_URL" target="_blank" rel="noopener noreferrer" class="underline">{{ OSM_CREDIT }}</a>,
            <a :href="PROTOMAPS_URL" target="_blank" rel="noopener noreferrer" class="underline">{{ PROTOMAPS_CREDIT }}</a><template v-if="showLandcoverCredit">. {{ ESA_CREDIT }}</template>
            &middot;
            <a
              :href="creditsHref"
              :target="inDialog ? '_blank' : undefined"
              :rel="inDialog ? 'noopener noreferrer' : undefined"
              class="underline"
              data-testid="location-map-credits-link"
              @click="openCredits"
            >{{ t('location-map-credits-link') }}</a>
          </span>
        </div>
        <!-- The full credit on one line, unseen, so the map can tell when it won't fit. -->
        <span
          ref="creditMeasure"
          class="nd-map-credit-measure invisible absolute bottom-0 left-0 whitespace-nowrap px-1.5 py-0.5 text-2xs"
          aria-hidden="true"
        >&copy; {{ OSM_CREDIT }}, {{ PROTOMAPS_CREDIT }}<template v-if="showLandcoverCredit">. {{ ESA_CREDIT }}</template> &middot; {{ t('location-map-credits-link') }}</span>
        <div
          v-if="showFoot"
          class="pointer-events-auto flex w-full flex-wrap items-center gap-x-3 gap-y-1 border-t border-default bg-surface px-3 py-2 text-xs"
          role="status"
          data-testid="location-map-unavailable"
        >
          <span class="text-secondary">{{ t('location-map-unavailable') }}</span>
          <span v-if="fallbackAddress" class="text-primary">{{ fallbackAddress }}</span>
          <LinkButton v-if="mapsUrl" :href="mapsUrl" variant="secondary" size="xs" @click.prevent="openMaps">
            {{ t('location-map-open-in-maps') }}
          </LinkButton>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
/*
 * One signal per meaning. Marks are a strong neutral, the primary text
 * colour, edged in the opposite tone so they part from roads and names;
 * the accent belongs to the selected pin (and the pin being placed), with
 * a light edge so it stays apart from the orange of a motorway.
 */
.nd-location-map {
  --nd-map-neutral: var(--color-primary);
  --nd-map-neutral-edge: var(--color-surface);
  --nd-map-accent-edge: var(--color-surface);
}
.nd-location-map.nd-map-dark {
  --nd-map-neutral-edge: var(--color-app);
  --nd-map-accent-edge: var(--color-primary);
}
.nd-map-viewport {
  touch-action: none;
  cursor: grab;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
}
/* One finger scrolls the page; two move the map (the engine takes those). */
.nd-map-cooperative .nd-map-viewport {
  touch-action: pan-x pan-y;
}
.nd-map-viewport:active {
  cursor: grabbing;
}
.nd-map-static .nd-map-viewport {
  touch-action: auto;
  cursor: inherit;
}
.nd-map-viewport:focus-visible {
  box-shadow: inset 0 0 0 2px var(--color-accent-ui);
}
.nd-map-stage {
  position: absolute;
  inset: 0;
  pointer-events: none;
  transition: opacity 0.14s;
}
.nd-map-stage.nd-map-labels-off {
  opacity: 0;
}
.nd-map-stage :deep(.nd-map-level) {
  position: absolute;
  left: 0;
  top: 0;
  width: 0;
  height: 0;
  transform-origin: 0 0;
  will-change: transform;
  transition: opacity 0.14s;
}
.nd-map-stage :deep(.nd-map-level.nd-map-rest) {
  will-change: auto;
}
.nd-map-stage :deep(.nd-map-level.nd-map-out) {
  opacity: 0;
}
.nd-map-stage :deep(.nd-map-tile) {
  position: absolute;
  display: block;
  max-width: none;
  pointer-events: none;
  -webkit-user-drag: none;
  opacity: 0;
  transition: opacity 0.16s ease-out;
}
.nd-map-stage :deep(.nd-map-tile.nd-map-on) {
  opacity: 1;
}

/* A mark's element sits at its point; what's inside hangs off that point. */
.nd-map-pin {
  --nd-map-pin: var(--nd-map-neutral);
  --nd-map-halo: var(--nd-map-neutral-edge);
  position: absolute;
  left: 0;
  top: 0;
  width: 0;
  height: 0;
}
/* A numbered pin fanned apart from another moves inside its mark, which
   stays at the true point; a leader runs back to it, with a dot on it. */
.nd-map-fan {
  position: absolute;
  left: 0;
  top: 0;
  width: 0;
  height: 0;
}
.nd-map-leader {
  position: absolute;
  left: 0;
  top: -0.75px;
  height: 1.5px;
  transform-origin: 0 50%;
  background: var(--nd-map-pin);
  box-shadow: 0 0 0 1px var(--nd-map-halo);
  pointer-events: none;
}
.nd-map-leader::before {
  content: '';
  position: absolute;
  left: -3px;
  top: -2.25px;
  width: 6px;
  height: 6px;
  border-radius: 9999px;
  background: var(--nd-map-pin);
  box-shadow: 0 0 0 1.5px var(--nd-map-halo);
}
.nd-map-selected,
.nd-map-dragging {
  --nd-map-pin: var(--color-accent);
  --nd-map-halo: var(--nd-map-accent-edge);
}
/* A town circle lies under the pins near it, so their numbers read; the
   selected, pointed-at or dragged mark lies over everything. */
.nd-map-pin {
  z-index: 1;
}
.nd-map-pin.nd-map-area {
  z-index: 0;
}
.nd-map-pin.nd-map-selected,
.nd-map-pin.nd-map-highlighted,
.nd-map-pin.nd-map-dragging {
  z-index: 2;
}
.nd-map-hit {
  position: absolute;
  left: -20px;
  top: -40px;
  width: 40px;
  height: 44px;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  padding: 0;
  border: 0;
  background: none;
  border-radius: 8px;
  -webkit-tap-highlight-color: transparent;
}
.nd-location-map:not(.nd-map-static) .nd-map-hit {
  pointer-events: auto;
}
button.nd-map-hit {
  cursor: pointer;
}
.nd-map-hit.nd-map-grab {
  cursor: grab;
  touch-action: none;
}
.nd-map-dragging .nd-map-hit {
  cursor: grabbing;
}
.nd-map-hit:focus-visible,
.nd-map-cluster:focus-visible {
  outline: 2px solid var(--color-accent-ui);
  outline-offset: 2px;
}

/* Solid: exact. The glyph holds the pin and any number in it. */
.nd-map-glyph {
  position: relative;
  display: block;
  width: 28px;
  height: 36px;
  margin-bottom: 4px;
  transform-origin: 50% 100%;
  transition: transform 0.12s ease-out;
  filter: drop-shadow(0 1px 2px var(--shadow-inset-dark));
}
.nd-map-marker {
  display: block;
  width: 28px;
  height: 36px;
  overflow: visible;
}
.nd-map-marker-body {
  fill: var(--nd-map-pin);
  stroke: var(--nd-map-halo);
  stroke-width: 2;
}
.nd-map-marker-eye {
  fill: var(--nd-map-halo);
}
/* Hollow: the street, or a place that wasn't confirmed. */
.nd-map-hollow .nd-map-marker-body {
  fill: var(--nd-map-halo);
  stroke: var(--nd-map-pin);
  stroke-width: 2.5;
}
.nd-map-hollow .nd-map-marker-eye {
  fill: none;
  stroke: var(--nd-map-pin);
  stroke-width: 2;
}
/* Dashed: a place suggested for a job, which nobody has saved. */
.nd-map-suggested .nd-map-marker-body {
  fill: var(--nd-map-halo);
  stroke: var(--nd-map-pin);
  stroke-width: 2.5;
  stroke-dasharray: 4 2.5;
}
.nd-map-suggested .nd-map-marker-eye {
  fill: none;
  stroke: var(--nd-map-pin);
  stroke-width: 2;
}
.nd-map-suggested .nd-map-circle {
  border-style: dashed;
}
.nd-map-selected .nd-map-glyph,
.nd-map-dragging .nd-map-glyph {
  transform: scale(1.25);
}
.nd-map-highlighted .nd-map-glyph {
  transform: translateY(-4px) scale(1.12);
}
/* A job's place in the day, inside the pin's head. */
.nd-map-order {
  position: absolute;
  left: 0;
  top: 6px;
  width: 28px;
  height: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
  color: var(--nd-map-halo);
  font-variant-numeric: tabular-nums;
}
.nd-map-hollow .nd-map-order,
.nd-map-suggested .nd-map-order {
  color: var(--nd-map-pin);
}

/* Area: a town. A shaded circle with no pin, so nothing claims a spot. */
.nd-map-area .nd-map-hit {
  top: -28px;
  left: -28px;
  width: 56px;
  height: 56px;
  align-items: center;
}
.nd-map-circle {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 56px;
  height: 56px;
  border-radius: 9999px;
  border: 1.5px solid var(--nd-map-pin);
  box-shadow: 0 0 0 1.5px var(--nd-map-halo);
  transition: transform 0.12s ease-out;
}
.nd-map-circle::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background: var(--nd-map-pin);
  opacity: 0.18;
}
.nd-map-circle .nd-map-order {
  position: relative;
  top: 0;
  color: var(--nd-map-pin);
}
.nd-map-selected .nd-map-circle {
  transform: scale(1.15);
  border-width: 2.5px;
}
.nd-map-highlighted .nd-map-circle {
  transform: scale(1.1);
}

/* A name beside its mark, placed by the frame loop clear of the others. */
.nd-map-label {
  position: absolute;
  left: 0;
  top: 0;
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 2px 6px;
  border-radius: 6px;
  background: var(--color-surface);
  color: var(--color-primary);
  box-shadow: 0 0 0 1px var(--color-default), 0 1px 2px var(--shadow-inset-dark);
  pointer-events: none;
}
/* The selected pin's name with no room beside the pin: a bar inside the
   top edge, with a dot in the selected pin's colour to tie it to the pin. */
.nd-map-label.nd-map-label-bar {
  padding-left: 16px;
}
.nd-map-label.nd-map-label-bar::before {
  content: '';
  position: absolute;
  left: 6px;
  top: 50%;
  width: 6px;
  height: 6px;
  margin-top: -3px;
  border-radius: 9999px;
  background: var(--color-accent);
}

/* A circle with a count: several places close together. */
.nd-map-cluster {
  position: absolute;
  left: -18px;
  top: -18px;
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  border-radius: 9999px;
  background: var(--color-surface);
  color: var(--color-primary);
  border: 2px solid var(--nd-map-pin);
  box-shadow: 0 0 0 2px var(--nd-map-halo), 0 1px 3px var(--shadow-inset-dark);
  font-variant-numeric: tabular-nums;
  transition: transform 0.12s ease-out;
}
.nd-location-map:not(.nd-map-static) .nd-map-cluster {
  pointer-events: auto;
  cursor: pointer;
}
.nd-map-highlighted .nd-map-cluster {
  transform: scale(1.12);
}

/* Drop a pin: fixed at the centre, lifted while the map moves under it.
   It's the place being chosen, so it takes the accent. */
.nd-map-center {
  --nd-map-pin: var(--color-accent);
  --nd-map-halo: var(--nd-map-accent-edge);
  position: absolute;
  left: 50%;
  top: 50%;
  width: 0;
  height: 0;
  pointer-events: none;
}
.nd-map-center .nd-map-marker {
  position: absolute;
  left: -14px;
  top: -35px;
  transition: transform 0.15s ease-out;
  filter: drop-shadow(0 1px 2px var(--shadow-inset-dark));
}
.nd-map-center.nd-map-lifted .nd-map-marker {
  transform: translateY(-10px);
}
.nd-map-center-shadow {
  position: absolute;
  left: -4px;
  top: -2px;
  width: 8px;
  height: 4px;
  border-radius: 9999px;
  background: var(--shadow-inset-dark);
}
@media (prefers-reduced-motion: reduce) {
  .nd-map-stage,
  .nd-map-stage :deep(.nd-map-level),
  .nd-map-stage :deep(.nd-map-tile),
  .nd-map-glyph,
  .nd-map-marker,
  .nd-map-cluster,
  .nd-map-circle {
    transition: none;
  }
}

.nd-map-credit a {
  color: inherit;
}
.nd-map-credit a:focus-visible,
.nd-map-credit-toggle:focus-visible {
  outline: 2px solid var(--color-accent-ui);
  outline-offset: -2px;
}
</style>
