<!--
A map drawn from SVG tiles, with pins in the app's own DOM.

One component for every place a map shows: a static map in a card, a
single pin under an address or on a ticket, many pins in Places with
clusters, selection and hover linked to a list, a pin someone drags, and
a fixed centre pin the map moves under (Drop a pin, Move pin). It fills
its container; give the container a size.

One mark per meaning: a solid pin is exact, a hollow pin matched only the
street or wasn't confirmed, and a shaded circle with no pin is a town.
Anything approximate also says so in words, with its reason, since a wrong
pin that looks exact is the failure this exists to prevent.

When the tile host can't be reached, the pins stay on a plain surface in
the map's land colour, a line at the foot gives the address and Open in
Maps, and the map quietly tries again. Nothing around it breaks.

Web and mobile share it: the mobile app runs this frontend. The maths is
in `@nosdesk/core/utils/mapTiles`; the gestures are in `mapEngine.ts`.
-->
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useId, watch } from 'vue'
import { useFluent } from 'fluent-vue'

import IconButton from '@/components/common/IconButton.vue'
import LinkButton from '@/components/common/LinkButton.vue'
import { openExternalUrl } from '@/platform'
import { useThemeStore } from '@/stores/theme'
import {
  DEFAULT_TILE_SOURCE,
  LANDCOVER_MAX_ZOOM,
  approximateReason,
  clusterPoints,
  fitBounds,
  landColour,
  markerKind,
  openInMapsUrl,
  project,
  resolvePalette,
  tileUrl,
  unproject,
  worldSize,
  zoomForPrecision,
  type LatLon,
  type MarkerKind,
  type TileKind,
  type TileSource,
} from '@nosdesk/core/utils/mapTiles'
import { MapEngine, type MapBounds, type MapStatus, type MapView } from './mapEngine'
import { mapPalette } from './mapPalette'
import type { MapPin } from './types'

interface Props {
  pins?: MapPin[]
  /** The selected pin's id (`v-model:selected`). */
  selected?: string | null
  /** The pin a linked list is pointing at (`v-model:highlighted`). The map
   *  sets it while the pointer is over a pin, and lifts the pin it names. */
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
  /** The map's accessible name. */
  label?: string
  /** The address for the foot line when tiles fail, and for Open in Maps.
   *  Defaults to the selected or only pin's label. */
  address?: string | null
  /** For a map inside a scrolling page: a plain wheel scrolls the page, and
   *  zooming takes Ctrl or Cmd, or a trackpad pinch. */
  cooperative?: boolean
  /** Pixels at the foot covered by something else (a phone sheet), so the
   *  attribution and the foot line sit above it. */
  insetBottom?: number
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
  label: undefined,
  address: null,
  cooperative: false,
  insetBottom: 0,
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

const viewport = ref<HTMLElement | null>(null)
const baseStage = ref<HTMLElement | null>(null)
const labelStage = ref<HTMLElement | null>(null)
const engine = shallowRef<MapEngine | null>(null)
const status = ref<MapStatus>('loading')
const dataZoom = ref<number | null>(null)
const clusterZoom = ref<number | null>(null)
const moving = ref(false)
const wheelHint = ref(false)
let wheelHintTimer: ReturnType<typeof setTimeout> | null = null
let resizeObserver: ResizeObserver | null = null
let placed = false

// ---- Tiles and colour -------------------------------------------------------

const dark = computed(() => theme.effectiveTheme.meta.isDark)
const palette = computed(() =>
  props.tileSource ? resolvePalette(props.tileSource, mapPalette(theme.effectiveTheme), dark.value) : 'light',
)
const land = computed(() => landColour(palette.value))
/** Changes only when a tile URL would, so a parent passing a fresh source
 *  object on each render doesn't reload every tile. */
const tileKey = computed(() => {
  const s = props.tileSource
  return s ? `${s.scheme}|${s.base}|${s.scheme === 'versioned' ? s.version : ''}|${palette.value}` : ''
})

function makeTileUrl(): (z: number, x: number, y: number, kind: TileKind) => string {
  const source = props.tileSource ?? DEFAULT_TILE_SOURCE
  const p = palette.value
  const d = dark.value
  return (z, x, y, kind) => tileUrl(source, p, d, z, x, y, kind)
}

const unavailable = computed(() => status.value === 'unavailable')
const noTiles = computed(() => props.tileSource === null)
const mapLabel = computed(() => props.label ?? t('location-map-label'))
const showLandcoverCredit = computed(() => dataZoom.value !== null && dataZoom.value <= LANDCOVER_MAX_ZOOM)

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
  highlighted: boolean
}

/** What's drawn: pins on their own, and clusters. The selected pin and any
 *  draggable one never join a cluster, so they stay where you can see them. */
const marks = computed<{ singles: MapPin[]; clusters: ClusterMark[] }>(() => {
  const pins = shownPins.value
  const z = clusterZoom.value
  if (!props.cluster || pins.length < 2 || z === null) return { singles: ordered(pins), clusters: [] }
  const free = pins.filter((p) => p.id !== props.selected && !p.draggable)
  const byId = new Map(pins.map((p) => [p.id, p]))
  const singles = pins.filter((p) => p.id === props.selected || p.draggable)
  const clusters: ClusterMark[] = []
  for (const c of clusterPoints(free, z, CLUSTER_RADIUS)) {
    if (c.ids.length === 1) singles.push(byId.get(c.ids[0])!)
    else {
      clusters.push({
        key: `c:${c.ids[0]}:${c.ids.length}`,
        ids: c.ids,
        center: c.center,
        highlighted: !!props.highlighted && c.ids.includes(props.highlighted),
      })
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
  return approximateReason(quality(p)) ? t('location-map-pin-approximate', { label: p.label }) : p.label
}

/** A selected pin carries its name. With no tiles, every pin does, so where
 *  they sit against each other still reads. */
function showLabel(p: MapPin): boolean {
  if (props.selectable && p.id === props.selected) return true
  return unavailable.value && props.pins.length > 1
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
  return openInMapsUrl(point, approximate ? text : (text || p?.label || ''), apple ? 'apple' : 'google', approximate)
})

function openMaps(): void {
  if (mapsUrl.value) void openExternalUrl(mapsUrl.value)
}

// ---- Placing marks ----------------------------------------------------------

const markEls = new Map<string, { el: HTMLElement; at: LatLon }>()

function setTransform(el: HTMLElement, at: LatLon): void {
  const e = engine.value
  if (!e) return
  const s = e.toScreen(at)
  el.style.transform = `translate3d(${Math.round(s.x)}px,${Math.round(s.y)}px,0)`
}

/** Registers a mark and places it at once, so a new pin never shows a frame
 *  in the corner before the engine's next frame moves it. */
function markRef(key: string, at: LatLon) {
  return (el: unknown) => {
    if (el instanceof HTMLElement) {
      markEls.set(key, { el, at })
      setTransform(el, at)
    } else markEls.delete(key)
  }
}

/** Runs inside the engine's frame: writes transforms, reads nothing. */
function placeMarks(): void {
  const e = engine.value
  if (!e) return
  for (const { el, at } of markEls.values()) setTransform(el, at)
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
    // fail, so pins fit in the space above it.
    const reserve = Math.min(height / 3, props.insetBottom + (unavailable.value ? 72 : 20))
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
  if (!props.selectable || !props.selected) return
  if (target instanceof Element && target.closest('[data-map-pin]')) return
  emit('update:selected', null)
}

function showWheelHint(): void {
  wheelHint.value = true
  if (wheelHintTimer) clearTimeout(wheelHintTimer)
  wheelHintTimer = setTimeout(() => (wheelHint.value = false), 1600)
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
      if (s === 'unavailable' && !e.userMoved) void nextTick(() => fit())
    },
    onRest: (view) => {
      emit('view', { ...view, bounds: e.bounds })
      if (props.centerPin) emit('center', view.center)
    },
    onMotion: (m) => (moving.value = m),
    onWheelPassed: showWheelHint,
    onTap,
  })
  engine.value = e
  known = new Map(props.pins.map((p) => [p.id, where(p)]))
  resizeObserver = new ResizeObserver((entries) => {
    const r = entries[entries.length - 1]?.contentRect
    if (!r) return
    e.setSize(r.width, r.height)
    // The first real size places the map; later ones keep the view once
    // the person has moved it.
    if (!placed || !e.userMoved) fit()
  })
  resizeObserver.observe(v)
}

function stop(): void {
  resizeObserver?.disconnect()
  resizeObserver = null
  engine.value?.destroy()
  engine.value = null
  markEls.clear()
}

function onOnline(): void {
  engine.value?.retry()
}

onMounted(() => {
  window.addEventListener('online', onOnline)
  start()
})

onBeforeUnmount(() => {
  window.removeEventListener('online', onOnline)
  if (wheelHintTimer) clearTimeout(wheelHintTimer)
  stop()
})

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
    class="nd-location-map relative isolate h-full w-full overflow-hidden"
    :class="{ 'nd-map-dark': dark, 'nd-map-static': !interactive }"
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
            :ref="markRef(c.key, c.center)"
            class="nd-map-pin"
            :class="{ 'nd-map-highlighted': c.highlighted }"
            data-map-pin
            data-kind="cluster"
          >
            <component
              :is="interactive ? 'button' : 'span'"
              :type="interactive ? 'button' : undefined"
              class="nd-map-cluster text-xs font-semibold"
              :aria-label="t('location-map-cluster', { count: c.ids.length })"
              @click="openCluster(c)"
            >
              {{ c.ids.length }}
            </component>
          </div>

          <div
            v-for="pin in marks.singles"
            :key="pin.id"
            :ref="markRef(pin.id, pin)"
            class="nd-map-pin"
            :class="[
              `nd-map-${kindOf(pin)}`,
              {
                'nd-map-selected': pin.id === selected,
                'nd-map-highlighted': pin.id === highlighted,
                'nd-map-dragging': dragging?.id === pin.id,
              },
            ]"
            data-map-pin
            :data-kind="kindOf(pin)"
          >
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
              <span v-if="kindOf(pin) === 'area'" class="nd-map-circle" aria-hidden="true" />
              <svg v-else class="nd-map-marker" viewBox="0 0 28 36" aria-hidden="true">
                <path class="nd-map-marker-body" d="M14 34.5S25 23.4 25 14A11 11 0 0 0 3 14c0 9.4 11 20.5 11 20.5Z" />
                <circle class="nd-map-marker-eye" cx="14" cy="14" r="4.25" />
              </svg>
            </component>
            <span v-if="showLabel(pin)" class="nd-map-label text-xs font-semibold" aria-hidden="true">
              {{ pin.label }}
            </span>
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
        v-if="focusReason"
        class="pointer-events-none absolute left-2 top-2 rounded-md border border-default bg-surface px-2 py-1 text-xs text-primary shadow-sm"
        :class="interactive ? 'max-w-[calc(100%-4.5rem)]' : 'max-w-[calc(100%-1rem)]'"
        data-testid="location-map-approximate"
      >
        {{ reasonText }}
      </div>

      <div
        v-if="interactive"
        class="absolute right-2 top-2 flex flex-col overflow-hidden rounded-md border border-default bg-surface shadow-sm"
      >
        <IconButton :label="t('location-map-zoom-in')" icon="zoomIn" size="sm" tooltip-side="left" @click="engine?.zoomIn()" />
        <IconButton :label="t('location-map-zoom-out')" icon="zoomOut" size="sm" tooltip-side="left" @click="engine?.zoomOut()" />
      </div>

      <div
        v-if="wheelHint"
        class="pointer-events-none absolute inset-x-0 top-1/2 flex -translate-y-1/2 justify-center px-4"
        aria-hidden="true"
      >
        <span class="rounded-md bg-surface px-3 py-1.5 text-xs text-primary shadow-sm">
          {{ t('location-map-wheel-hint', { key: wheelKey }) }}
        </span>
      </div>

      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 flex flex-col items-start"
        :style="{ bottom: `${insetBottom}px` }"
      >
        <div
          class="nd-map-credit pointer-events-auto max-w-full rounded-tr-md bg-surface px-1.5 py-0.5 text-2xs text-secondary"
          data-testid="location-map-credit"
        >
          &copy;
          <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noopener noreferrer" class="underline">OpenStreetMap contributors</a>,
          <a href="https://protomaps.com" target="_blank" rel="noopener noreferrer" class="underline">Protomaps</a><template v-if="showLandcoverCredit">.
            &copy; ESA WorldCover project 2020 / Contains modified Copernicus Sentinel data (2020) processed by ESA WorldCover consortium</template>
        </div>
        <div
          v-if="unavailable"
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
.nd-location-map {
  /* Unselected marks' fill. The selected pin keeps the accent below, so
     this one value can change (say, to a neutral) without touching what
     "selected" looks like. */
  --nd-map-pin-fill: var(--color-accent);
  /* A light edge around every mark, so a pin stays apart from the muted
     orange of a motorway in both themes. */
  --nd-map-halo: var(--color-surface);
}
.nd-location-map.nd-map-dark {
  --nd-map-halo: var(--color-primary);
}
.nd-map-viewport {
  touch-action: none;
  cursor: grab;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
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
  --nd-map-pin: var(--nd-map-pin-fill);
  position: absolute;
  left: 0;
  top: 0;
  width: 0;
  height: 0;
}
.nd-map-selected,
.nd-map-highlighted,
.nd-map-dragging {
  z-index: 1;
}
.nd-map-selected {
  --nd-map-pin: var(--color-accent);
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

/* Solid: exact. */
.nd-map-marker {
  width: 28px;
  height: 36px;
  margin-bottom: 4px;
  overflow: visible;
  transform-origin: 50% 100%;
  transition: transform 0.12s ease-out;
  filter: drop-shadow(0 1px 2px var(--shadow-inset-dark));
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
.nd-map-selected .nd-map-marker,
.nd-map-dragging .nd-map-marker {
  transform: scale(1.25);
}
.nd-map-highlighted .nd-map-marker {
  transform: translateY(-4px) scale(1.12);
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
  display: block;
  width: 56px;
  height: 56px;
  border-radius: 9999px;
  background: var(--color-accent-muted);
  border: 1.5px solid var(--nd-map-pin);
  box-shadow: 0 0 0 1.5px var(--nd-map-halo);
  transition: transform 0.12s ease-out;
}
.nd-map-selected .nd-map-circle {
  transform: scale(1.15);
  border-width: 2.5px;
}
.nd-map-highlighted .nd-map-circle {
  transform: scale(1.1);
}

/* A selected pin's name, beside it. */
.nd-map-label {
  position: absolute;
  left: 18px;
  top: -34px;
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
.nd-map-area .nd-map-label {
  left: 32px;
  top: -12px;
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

/* Drop a pin: fixed at the centre, lifted while the map moves under it. */
.nd-map-center {
  --nd-map-pin: var(--color-accent);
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
  .nd-map-marker,
  .nd-map-cluster,
  .nd-map-circle {
    transition: none;
  }
}

.nd-map-credit a {
  color: inherit;
}
</style>
