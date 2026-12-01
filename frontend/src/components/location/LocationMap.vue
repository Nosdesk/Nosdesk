<!--
A map drawn from SVG tiles, with pins in the app's own DOM.

One component for every place a map shows: a single pin under an address
or on a ticket, many selectable pins in a site browser, and a pin someone
can move by hand. It fills its container; give the container a height.

Pins in full accent colour, the map's own orange only muted on motorways.
A pin that isn't a confirmed house, or was matched in a neighbouring
suburb, is drawn as an area with an Approximate label, since a wrong pin
that looks exact is the failure this exists to prevent.

When the tile host can't be reached, the map becomes a plain panel with the
address and Open in Maps, and nothing around it breaks.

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
  fitBounds,
  openInMapsUrl,
  tileUrl,
  zoomForPrecision,
  type ApproximateReason,
  type LatLon,
  type TileSource,
} from '@nosdesk/core/utils/mapTiles'
import { MapEngine, type MapBounds, type MapStatus, type MapView } from './mapEngine'
import { mapPalette } from './mapPalette'
import type { MapPin } from './types'

interface Props {
  pins?: MapPin[]
  /** The selected pin's id (`v-model:selected`). */
  selected?: string | null
  /** Pins can be chosen with a click, a tap, or Enter. */
  selectable?: boolean
  /** Where to look when there are no pins. */
  center?: LatLon | null
  /** The opening zoom. By default the map fits its pins. */
  zoom?: number | null
  /** Where tiles come from. Defaults to the production service. */
  tileSource?: TileSource
  /** The map's accessible name. */
  label?: string
  /** Shown in the panel that replaces the map when it can't load. Defaults
   *  to the selected or only pin's label. */
  address?: string | null
  /** For a map inside a scrolling page: a plain wheel scrolls the page, and
   *  zooming takes Ctrl or Cmd, or a trackpad pinch. */
  cooperative?: boolean
  minZoom?: number
  maxZoom?: number
}

const props = withDefaults(defineProps<Props>(), {
  pins: () => [],
  selected: null,
  selectable: false,
  center: null,
  zoom: null,
  tileSource: () => DEFAULT_TILE_SOURCE,
  label: undefined,
  address: null,
  cooperative: false,
  minZoom: 2,
  maxZoom: 18,
})

const emit = defineEmits<{
  'update:selected': [id: string | null]
  /** Someone moved a pin: on release of a drag, or on each arrow key. */
  move: [pin: { id: string; lat: number; lon: number }]
  /** The map came to rest after moving. */
  view: [view: MapView & { bounds: MapBounds }]
  status: [status: MapStatus]
}>()

const { $t: t } = useFluent()
const theme = useThemeStore()
const hintId = useId()

const viewport = ref<HTMLElement | null>(null)
const baseStage = ref<HTMLElement | null>(null)
const labelStage = ref<HTMLElement | null>(null)
const engine = shallowRef<MapEngine | null>(null)
const status = ref<MapStatus>('loading')
const dataZoom = ref<number | null>(null)
const wheelHint = ref(false)
const offline = ref(false)
let wheelHintTimer: ReturnType<typeof setTimeout> | null = null
let resizeObserver: ResizeObserver | null = null
let placed = false

const palette = computed(() => mapPalette(theme.effectiveTheme))
const dark = computed(() => theme.effectiveTheme.meta.isDark)
const urlFor = computed(() => {
  const source = props.tileSource
  const p = palette.value
  const d = dark.value
  return (z: number, x: number, y: number, kind: 'base' | 'lbl') => tileUrl(source, p, d, z, x, y, kind)
})

const unavailable = computed(() => offline.value || status.value === 'unavailable')
const mapLabel = computed(() => props.label ?? t('location-map-label'))

// A pin being dragged is drawn where the finger is until the parent takes
// the new position (or doesn't, and it springs back).
const dragging = ref<{ id: string; lat: number; lon: number } | null>(null)

const shownPins = computed(() => {
  const d = dragging.value
  const list = props.pins.map((p) => (d && p.id === d.id ? { ...p, lat: d.lat, lon: d.lon } : p))
  // The selected pin draws last, above the others.
  return props.selected ? [...list.filter((p) => p.id !== props.selected), ...list.filter((p) => p.id === props.selected)] : list
})

const focusPin = computed<MapPin | null>(() => {
  if (props.selected) return props.pins.find((p) => p.id === props.selected) ?? null
  return props.pins.length === 1 ? props.pins[0] : null
})

const reasonOf = (p: MapPin): ApproximateReason | null =>
  approximateReason({ precision: p.precision, placeConfirmed: p.placeConfirmed, source: p.source })

const focusReason = computed(() => (focusPin.value ? reasonOf(focusPin.value) : null))

const reasonText = computed(() => {
  switch (focusReason.value) {
    case 'street':
      return t('location-map-approximate-street')
    case 'locality':
      return t('location-map-approximate-locality')
    case 'place':
      return t('location-map-approximate-place')
    case 'unknown':
      return t('location-map-approximate-unknown')
    default:
      return ''
  }
})

const showLandcoverCredit = computed(() => dataZoom.value !== null && dataZoom.value <= LANDCOVER_MAX_ZOOM)

const fallbackAddress = computed(() => props.address ?? focusPin.value?.label ?? '')
const mapsUrl = computed(() => {
  const p = focusPin.value ?? (props.center ? { ...props.center, label: props.address ?? '' } : null)
  if (!p) return null
  const apple = typeof navigator !== 'undefined' && /iPhone|iPad|iPod|Macintosh/.test(navigator.userAgent)
  return openInMapsUrl(p, fallbackAddress.value, apple ? 'apple' : 'google')
})

function openMaps(): void {
  if (mapsUrl.value) void openExternalUrl(mapsUrl.value)
}

function pinName(p: MapPin): string {
  return reasonOf(p) ? t('location-map-pin-approximate', { label: p.label }) : p.label
}

// ---- Pin positions ----------------------------------------------------------

const pinEls = new Map<string, HTMLElement>()

function pinRef(id: string) {
  return (el: unknown) => {
    if (el instanceof HTMLElement) pinEls.set(id, el)
    else pinEls.delete(id)
  }
}

/** Runs inside the engine's frame: writes transforms, reads nothing. */
function placePins(): void {
  const e = engine.value
  if (!e) return
  for (const p of shownPins.value) {
    const el = pinEls.get(p.id)
    if (!el) continue
    const s = e.toScreen(p)
    el.style.transform = `translate3d(${Math.round(s.x)}px,${Math.round(s.y)}px,0)`
  }
  const z = e.dataZoom
  if (z !== dataZoom.value) dataZoom.value = z
}

// ---- Fitting ----------------------------------------------------------------

function fit(animate = false): void {
  const e = engine.value
  if (!e) return
  const { width, height } = e.size
  if (!width || !height) return
  const pins = props.pins
  if (pins.length) {
    const single = pins.length === 1 ? zoomForPrecision({ precision: pins[0].precision, placeConfirmed: pins[0].placeConfirmed, source: pins[0].source }) : 16
    const f = fitBounds(pins, width, height, {
      padding: 48,
      minZoom: props.minZoom,
      maxZoom: props.maxZoom,
      singleZoom: props.zoom ?? single,
    })
    if (f) e.setView(f.center, props.zoom ?? f.zoom, animate)
  } else if (props.center) {
    e.setView(props.center, props.zoom ?? 12, animate)
  } else {
    e.setView({ lat: 20, lon: 0 }, props.minZoom, animate)
  }
  placed = true
}

/** Pins changed: look again only if one is now out of view. A pin someone
 *  just dragged stays in view, so the map doesn't jump under them. */
function refitIfHidden(): void {
  const e = engine.value
  if (!e || !placed) return
  if (props.pins.some((p) => !e.contains(p, 24))) fit(true)
}

// ---- Dragging a pin ---------------------------------------------------------

let drag: { id: string; pointerId: number; dx: number; dy: number; left: number; top: number } | null = null

function onPinPointerDown(pin: MapPin, ev: PointerEvent): void {
  if (!pin.draggable || (ev.pointerType === 'mouse' && ev.button !== 0)) return
  const e = engine.value
  const v = viewport.value
  if (!e || !v) return
  // The pin takes this pointer, so the map doesn't pan under it.
  ev.stopPropagation()
  ev.preventDefault()
  const r = v.getBoundingClientRect()
  const at = e.toScreen(pin)
  drag = { id: pin.id, pointerId: ev.pointerId, dx: ev.clientX - r.left - at.x, dy: ev.clientY - r.top - at.y, left: r.left, top: r.top }
  ;(ev.currentTarget as HTMLElement).setPointerCapture?.(ev.pointerId)
  dragging.value = { id: pin.id, lat: pin.lat, lon: pin.lon }
}

function onPinPointerMove(ev: PointerEvent): void {
  const e = engine.value
  if (!drag || ev.pointerId !== drag.pointerId || !e) return
  const p = e.toLatLon(ev.clientX - drag.left - drag.dx, ev.clientY - drag.top - drag.dy)
  dragging.value = { id: drag.id, lat: p.lat, lon: p.lon }
  e.invalidate()
}

function onPinPointerUp(ev: PointerEvent): void {
  if (!drag || ev.pointerId !== drag.pointerId) return
  const d = dragging.value
  drag = null
  dragging.value = null
  if (d && ev.type === 'pointerup') emit('move', d)
  engine.value?.invalidate()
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
  if (props.selectable) emit('update:selected', pin.id)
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
  const reduced = typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  const e = new MapEngine({
    viewport: v,
    baseStage: baseStage.value,
    labelStage: labelStage.value,
    tileUrl: urlFor.value,
    minZoom: props.minZoom,
    maxZoom: props.maxZoom,
    cooperative: props.cooperative,
    reducedMotion: reduced,
    onFrame: placePins,
    onStatus: (s) => {
      status.value = s
      emit('status', s)
    },
    onRest: (view) => emit('view', { ...view, bounds: e.bounds }),
    onWheelPassed: showWheelHint,
    onTap,
  })
  engine.value = e
  resizeObserver = new ResizeObserver((entries) => {
    const r = entries[entries.length - 1]?.contentRect
    if (!r) return
    e.setSize(r.width, r.height)
    // The first real size places the map; later ones keep the view unless
    // the person hasn't touched it yet and it was fitted to pins.
    if (!placed || !e.userMoved) fit()
  })
  resizeObserver.observe(v)
}

function stop(): void {
  resizeObserver?.disconnect()
  resizeObserver = null
  engine.value?.destroy()
  engine.value = null
  pinEls.clear()
}

/** Back online: try the tile host again. */
function onOnline(): void {
  offline.value = false
  if (status.value === 'unavailable') status.value = 'loading'
}

function onOffline(): void {
  offline.value = true
}

onMounted(() => {
  offline.value = typeof navigator !== 'undefined' && navigator.onLine === false
  window.addEventListener('online', onOnline)
  window.addEventListener('offline', onOffline)
  start()
})

onBeforeUnmount(() => {
  window.removeEventListener('online', onOnline)
  window.removeEventListener('offline', onOffline)
  if (wheelHintTimer) clearTimeout(wheelHintTimer)
  stop()
})

watch(unavailable, (gone) => {
  if (gone) stop()
  else void nextTick(start)
})

watch(urlFor, (fn) => engine.value?.setTileUrl(fn))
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
watch(
  () => props.selected,
  () => void nextTick(() => engine.value?.invalidate()),
)

defineExpose({
  /** Show every pin again. */
  fit: () => fit(true),
  zoomIn: () => engine.value?.zoomIn(),
  zoomOut: () => engine.value?.zoomOut(),
  setView: (center: LatLon, zoom: number) => engine.value?.setView(center, zoom, true),
})
</script>

<template>
  <div class="nd-location-map relative isolate h-full w-full overflow-hidden bg-surface-alt" :data-status="unavailable ? 'unavailable' : status">
    <div
      v-if="unavailable"
      class="flex h-full w-full flex-col items-start justify-center gap-3 p-4"
      role="group"
      :aria-label="mapLabel"
      data-testid="location-map-fallback"
    >
      <p v-if="fallbackAddress" class="text-sm text-primary">{{ fallbackAddress }}</p>
      <p class="text-xs text-tertiary">{{ t('location-map-unavailable') }}</p>
      <LinkButton v-if="mapsUrl" :href="mapsUrl" variant="secondary" size="sm" @click.prevent="openMaps">
        {{ t('location-map-open-in-maps') }}
      </LinkButton>
    </div>

    <template v-else>
      <div
        ref="viewport"
        class="nd-map-viewport absolute inset-0 outline-none"
        :class="{ 'nd-map-cooperative': cooperative }"
        tabindex="0"
        role="region"
        :aria-label="mapLabel"
        :aria-describedby="hintId"
      >
        <div ref="baseStage" class="nd-map-stage" />
        <div ref="labelStage" class="nd-map-stage" />
        <div class="nd-map-stage">
          <div
            v-for="pin in shownPins"
            :key="pin.id"
            :ref="pinRef(pin.id)"
            class="nd-map-pin"
            :class="{
              'nd-map-pin-approx': !!reasonOf(pin),
              'nd-map-pin-selected': pin.id === selected,
              'nd-map-pin-dragging': dragging?.id === pin.id,
            }"
            data-map-pin
          >
            <component
              :is="selectable || pin.draggable ? 'button' : 'span'"
              :type="selectable || pin.draggable ? 'button' : undefined"
              :role="selectable || pin.draggable ? undefined : 'img'"
              class="nd-map-pin-hit"
              :class="{ 'nd-map-pin-grab': pin.draggable }"
              :aria-label="pinName(pin)"
              :aria-pressed="selectable ? pin.id === selected : undefined"
              :aria-describedby="pin.draggable ? `${hintId}-pin` : undefined"
              @pointerdown="onPinPointerDown(pin, $event)"
              @pointermove="onPinPointerMove"
              @pointerup="onPinPointerUp"
              @pointercancel="onPinPointerUp"
              @keydown="onPinKeyDown(pin, $event)"
              @click="onPinClick(pin)"
            >
              <span v-if="reasonOf(pin)" class="nd-map-area" aria-hidden="true"><span class="nd-map-dot" /></span>
              <svg v-else class="nd-map-marker" viewBox="0 0 28 36" aria-hidden="true">
                <path class="nd-map-marker-body" d="M14 34.5S25 23.4 25 14A11 11 0 0 0 3 14c0 9.4 11 20.5 11 20.5Z" />
                <circle class="nd-map-marker-eye" cx="14" cy="14" r="4.25" />
              </svg>
            </component>
          </div>
        </div>
      </div>

      <span :id="hintId" class="sr-only">{{ t('location-map-keyboard-hint') }}</span>
      <span :id="`${hintId}-pin`" class="sr-only">{{ t('location-map-pin-move-hint') }}</span>

      <div
        v-if="focusReason"
        class="pointer-events-none absolute left-2 top-2 flex max-w-[calc(100%-4.5rem)] flex-col gap-0.5 rounded-md border border-default bg-surface px-2 py-1.5 shadow-sm"
        data-testid="location-map-approximate"
      >
        <span class="text-xs font-semibold text-primary">{{ t('location-map-approximate') }}</span>
        <span class="text-2xs text-secondary">{{ reasonText }}</span>
      </div>

      <div class="absolute right-2 top-2 flex flex-col overflow-hidden rounded-md border border-default bg-surface shadow-sm">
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

      <div class="nd-map-credit absolute bottom-0 right-0 max-w-full rounded-tl-md bg-surface px-1.5 py-0.5 text-2xs text-secondary" data-testid="location-map-credit">
        &copy;
        <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noopener noreferrer" class="underline">OpenStreetMap contributors</a>,
        <a href="https://protomaps.com" target="_blank" rel="noopener noreferrer" class="underline">Protomaps</a><template v-if="showLandcoverCredit">.
          &copy; ESA WorldCover project 2020 / Contains modified Copernicus Sentinel data (2020) processed by ESA WorldCover consortium</template>
      </div>
    </template>
  </div>
</template>

<style scoped>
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
@media (prefers-reduced-motion: reduce) {
  .nd-map-stage :deep(.nd-map-level),
  .nd-map-stage :deep(.nd-map-tile) {
    transition: none;
  }
}

/* A pin's element sits at its point; what's inside hangs off that point. */
.nd-map-pin {
  position: absolute;
  left: 0;
  top: 0;
  width: 0;
  height: 0;
}
.nd-map-pin-selected {
  z-index: 1;
}
.nd-map-pin-hit {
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
  pointer-events: auto;
  border-radius: 8px;
  -webkit-tap-highlight-color: transparent;
}
button.nd-map-pin-hit {
  cursor: pointer;
}
.nd-map-pin-hit.nd-map-pin-grab {
  cursor: grab;
  touch-action: none;
}
.nd-map-pin-dragging .nd-map-pin-hit {
  cursor: grabbing;
}
.nd-map-pin-hit:focus-visible {
  outline: 2px solid var(--color-accent-ui);
  outline-offset: 2px;
}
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
  fill: var(--color-accent);
  stroke: var(--color-surface);
  stroke-width: 1.5;
}
.nd-map-marker-eye {
  fill: var(--color-surface);
}
.nd-map-pin-selected .nd-map-marker,
.nd-map-pin-dragging .nd-map-marker {
  transform: scale(1.18);
}

/* Approximate: an area, not a point. Softer, dashed, with only a small dot
   at the geocoded spot. */
.nd-map-pin-approx .nd-map-pin-hit {
  top: -22px;
  height: 44px;
  align-items: center;
}
.nd-map-area {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: 9999px;
  background: var(--color-accent-muted);
  border: 2px dashed var(--color-accent);
  transition: transform 0.12s ease-out;
}
.nd-map-dot {
  width: 10px;
  height: 10px;
  border-radius: 9999px;
  background: var(--color-accent);
  box-shadow: 0 0 0 2px var(--color-surface);
}
.nd-map-pin-selected .nd-map-area,
.nd-map-pin-dragging .nd-map-area {
  transform: scale(1.15);
}

.nd-map-credit a {
  color: inherit;
}
</style>
