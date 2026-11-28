<!--
LineChart — a single-measure daily time-series rendered as an SVG
polyline. No charting library; the data shape is small (≤365 daily
buckets even for the longest preset), the visual vocabulary is one
line + a baseline + axis ticks, and pulling in a charting dep
would dwarf the actual chart code.

Reads the global time range (useTimeRange) so it re-fetches when
the time-range chip cluster changes. viz_config carries the
measure + time_field + grain (day-only for v1). Drill-through to
the filtered ticket list lands in Wave 6.
-->
<script setup lang="ts">
import { ticketListLink } from '@/utils/ticketListLink'
import { computed, ref } from 'vue'
import { useQuery } from '@pinia/colada'
import { useFluent } from 'fluent-vue'
import { useTimeRange } from '@/composables/useTimeRange'
import { useElementSize } from '@/composables/useElementSize'
import { labelGap, useAxisFont } from './axisFont'
import { useDateStore } from '@nosdesk/core/stores/dateStore'
import {
  analyticsService,
  type TsMeasure,
  type TsTimeField,
  type TimeseriesBucket,
} from '@/services/analyticsService'
import { monotonePath } from './seriesPath'

let gradientUidCounter = 0
function nextGradientUid(): number {
  gradientUidCounter += 1
  return gradientUidCounter
}

const props = withDefaults(
  defineProps<{
    measure: TsMeasure
    timeField: TsTimeField
    /** Saved-view uuid for drill-through. When set, the chart
     *  surface becomes a router-link to `/tickets?view=<uuid>`. */
    viewUuid?: string
  }>(),
  {
    measure: 'count',
    timeField: 'created_at',
  },
)

const fluent = useFluent()
const t = (k: string) => fluent.$t(k)

// Unique gradient id per instance so multiple charts on one dashboard
// don't share (and clobber) the same <linearGradient> definition.
const gradientId = `lc-area-${nextGradientUid()}`

const { window: timeWindow, compare, priorWindow, grain } = useTimeRange()
const dateStore = useDateStore()

// The user's effective timezone. The backend aligns buckets to it and
// the axis labels render in it, so a "today" hourly view lands on the
// user's local hours regardless of the server's or browser's zone.
const tz = computed(() => dateStore.effectiveTimezone)

// The service supports hour | day; week/month grains (power-use
// overrides, never produced by a preset) collapse to day.
const seriesGrain = computed<'hour' | 'day'>(() => (grain.value === 'hour' ? 'hour' : 'day'))

const query = useQuery({
  key: () => [
    'dashboard',
    'timeseries',
    props.measure,
    props.timeField,
    seriesGrain.value,
    tz.value,
    timeWindow.value.from,
    timeWindow.value.to,
  ],
  query: () =>
    analyticsService.timeseries({
      measure: props.measure,
      time_field: props.timeField,
      from: timeWindow.value.from,
      to: timeWindow.value.to,
      grain: seriesGrain.value,
      tz: tz.value,
    }),
})

// Compare-to-prior: fetch the equal-length window immediately before
// the current one, rendered as a faint overlay. The key carries
// `compare` so toggling refetches; when compare is off the query
// resolves to empty buckets without hitting the network.
const priorQuery = useQuery({
  key: () => [
    'dashboard',
    'timeseries-prior',
    props.measure,
    props.timeField,
    seriesGrain.value,
    tz.value,
    priorWindow.value.from,
    priorWindow.value.to,
    compare.value,
  ],
  query: () =>
    compare.value
      ? analyticsService.timeseries({
          measure: props.measure,
          time_field: props.timeField,
          from: priorWindow.value.from,
          to: priorWindow.value.to,
          grain: seriesGrain.value,
          tz: tz.value,
        })
      : Promise.resolve({ buckets: [] }),
})

const buckets = computed<TimeseriesBucket[]>(() => query.data.value?.buckets ?? [])
const priorBuckets = computed<TimeseriesBucket[]>(() =>
  compare.value ? priorQuery.data.value?.buckets ?? [] : [],
)
const loading = computed(() => query.status.value === 'pending' && buckets.value.length === 0)
const hasError = computed(() => query.status.value === 'error')
const isEmpty = computed(() => !loading.value && !hasError.value && buckets.value.every((b) => b.value === 0))

// Real-pixel geometry. The SVG is drawn 1:1 against the measured
// container (viewBox === pixel size) instead of a fixed box stretched
// with preserveAspectRatio="none", which distorted text and strokes.
// `containerRef` is an absolutely-positioned box (see template), so its
// size is purely layout-driven — the SVG inside it can't feed its
// intrinsic aspect ratio back into the container height. useElementSize
// keeps width/height current across every resize.
const containerRef = ref<HTMLElement | null>(null)
const { width, height } = useElementSize(containerRef)

// Axis labels are `text-2xs` and follow the text size; the gutters that
// hold them grow with them.
const { axisFont, gutter } = useAxisFont(containerRef, { width, height })
const PAD_RIGHT = 12
const PAD_TOP = 12
const innerW = computed(() => Math.max(0, width.value - gutter(32) - PAD_RIGHT))
const innerH = computed(() => Math.max(0, height.value - PAD_TOP - gutter(22)))
const baselineY = computed(() => PAD_TOP + innerH.value)

interface Pt {
  x: number
  y: number
}

const chart = computed(() => {
  const data = buckets.value
  if (data.length === 0 || innerW.value <= 0 || innerH.value <= 0) {
    return { linePath: '', areaPath: '', priorPath: '', last: null as Pt | null, max: 0, yTicks: [] as number[] }
  }
  const prior = priorBuckets.value
  // Scale both series to the same ceiling so the overlay is
  // comparable to the current line (max across both windows).
  const max = Math.max(...data.map((b) => b.value), ...prior.map((b) => b.value), 1)
  // Round the y-axis ceiling to a nice value so ticks are
  // readable. Tens for two-digit ranges, hundreds for three, etc.
  const niceMax = niceCeiling(max)
  const w = innerW.value
  const h = innerH.value
  const base = baselineY.value
  const toPoints = (arr: TimeseriesBucket[]): Pt[] => {
    const step = arr.length > 1 ? w / (arr.length - 1) : 0
    return arr.map((b, i) => ({
      x: gutter(32) + i * step,
      y: PAD_TOP + h - (b.value / niceMax) * h,
    }))
  }
  const pts = toPoints(data)
  const linePath = monotonePath(pts)
  // Close the smoothed line down to the baseline for the gradient
  // fill, giving the chart visual body instead of a lone stroke.
  const areaPath =
    pts.length > 0
      ? `${linePath} L${pts[pts.length - 1].x.toFixed(1)},${base.toFixed(1)} L${pts[0].x.toFixed(1)},${base.toFixed(1)} Z`
      : ''
  // Y-axis ticks at 0, max/2, max — three labels so the eye can
  // anchor without crowding.
  const yTicks = [0, niceMax / 2, niceMax]
  return {
    linePath,
    areaPath,
    priorPath: monotonePath(toPoints(prior)),
    last: pts.length > 0 ? pts[pts.length - 1] : null,
    max: niceMax,
    yTicks,
  }
})

function niceCeiling(n: number): number {
  if (n <= 5) return 5
  if (n <= 10) return 10
  const magnitude = Math.pow(10, Math.floor(Math.log10(n)))
  return Math.ceil(n / magnitude) * magnitude
}

function tickY(value: number): number {
  const max = chart.value.max || 1
  const h = innerH.value
  return PAD_TOP + h - (value / max) * h
}

interface XTick {
  x: number
  label: string
  anchor: 'start' | 'middle' | 'end'
}

// Span of the active window in whole days. Drives the axis tick unit
// so labels stay legible from a week out to a multi-year range.
const spanDays = computed(() =>
  Math.max(
    1,
    Math.round(
      (new Date(timeWindow.value.to).getTime() - new Date(timeWindow.value.from).getTime()) / 86_400_000,
    ),
  ),
)

const xLabels = computed<XTick[]>(() => {
  const data = buckets.value
  if (data.length === 0 || innerW.value <= 0) return []
  const n = data.length
  const step = n > 1 ? innerW.value / (n - 1) : 0
  // Labels sit on bucket indices, matching how the line points are
  // placed, so each tick lands under the curve it annotates.
  const xAt = (i: number) => gutter(32) + i * step
  const ts = (i: number) => new Date(data[i].ts)

  // Pick the tick unit by span. Hourly (today) labels the time of
  // day; short day windows label "Jun 15"; up to ~a year labels the
  // month; beyond that labels just the year so a 3-year view reads as
  // "2024 2025 2026" rather than crowded day stamps.
  const coarse = seriesGrain.value !== 'hour' && spanDays.value > 45
  const yearOnly = spanDays.value > 400
  const fmt = (i: number): string => {
    const d = ts(i)
    if (seriesGrain.value === 'hour')
      return d.toLocaleTimeString(dateStore.locale, { hour: 'numeric', timeZone: tz.value })
    if (yearOnly) return d.toLocaleDateString(dateStore.locale, { year: 'numeric', timeZone: tz.value })
    if (coarse) return d.toLocaleDateString(dateStore.locale, { month: 'short', timeZone: tz.value })
    return d.toLocaleDateString(dateStore.locale, { month: 'short', day: 'numeric', timeZone: tz.value })
  }

  // Candidate indices. Fine tiers (hour / day) consider every bucket;
  // coarse tiers consider only the first bucket of each month or year
  // so a label is never repeated.
  const period = (i: number) =>
    yearOnly
      ? ts(i).toLocaleDateString(dateStore.locale, { year: 'numeric', timeZone: tz.value })
      : ts(i).toLocaleDateString(dateStore.locale, { month: 'numeric', year: 'numeric', timeZone: tz.value })
  const candidates: number[] = []
  if (coarse) {
    let prev = ''
    for (let i = 0; i < n; i += 1) {
      const p = period(i)
      if (p !== prev) {
        candidates.push(i)
        prev = p
      }
    }
  } else {
    for (let i = 0; i < n; i += 1) candidates.push(i)
  }

  // Greedy left-to-right, keeping a candidate only once it clears the
  // last kept label by the gap the widest label needs at the axis size
  // (`labelGap`), so nothing collides in a narrow widget or at a larger
  // text size, however dense the buckets are.
  const gap = labelGap(candidates.map(fmt), axisFont.value)
  const kept: number[] = []
  for (const i of candidates) {
    if (kept.length === 0 || xAt(i) - xAt(kept[kept.length - 1]) >= gap) kept.push(i)
  }
  // The fine tiers care about the latest value, so force the final
  // bucket in (dropping the prior label if it would crowd it).
  if (!coarse && kept[kept.length - 1] !== n - 1) {
    if (kept.length > 0 && xAt(n - 1) - xAt(kept[kept.length - 1]) < gap) kept.pop()
    kept.push(n - 1)
  }

  return kept.map((i, k) => ({
    x: xAt(i),
    label: fmt(i),
    // Anchor the edge labels inward so they don't clip the chart
    // edges; interior labels centre on their tick.
    anchor: k === 0 ? 'start' : k === kept.length - 1 ? 'end' : 'middle',
  }))
})
</script>

<template>
  <div class="flex flex-col w-full h-full">
    <div v-if="loading" class="flex-1 flex items-center justify-center text-tertiary text-xs">
      {{ t('dashboard-line-chart-loading') }}
    </div>
    <div v-else-if="hasError" class="flex-1 flex items-center justify-center text-status-error text-xs">
      {{ t('dashboard-line-chart-error') }}
    </div>
    <div v-else-if="isEmpty" class="flex-1 flex items-center justify-center text-tertiary text-xs">
      {{ t('dashboard-line-chart-empty') }}
    </div>
    <component
      v-else
      :is="props.viewUuid ? 'router-link' : 'div'"
      :to="props.viewUuid ? ticketListLink({ view: props.viewUuid }) : undefined"
      :class="[
        'relative block w-full h-full overflow-hidden',
        props.viewUuid ? 'transition-colors hover:bg-surface-hover rounded' : '',
      ]"
    >
    <!-- Absolutely-positioned measured box: its size comes from the
         layout (the widget cell), and the SVG fills it without being
         able to push the container taller via its own aspect ratio. -->
    <div ref="containerRef" class="absolute inset-0 text-2xs">
    <svg
      v-if="width > 0 && height > 0"
      :viewBox="`0 0 ${width} ${height}`"
      class="block w-full h-full"
      role="img"
      :aria-label="t('dashboard-line-chart-aria-label')"
    >
      <!-- Y-axis baseline + ticks. Drawn as faint horizontal rules
           so the line sits over a grid, not floating in a void. -->
      <g class="text-default" stroke="currentColor" stroke-width="1" opacity="0.4">
        <line
          v-for="value in chart.yTicks"
          :key="`gridline-${value}`"
          :x1="gutter(32)"
          :x2="width - PAD_RIGHT"
          :y1="tickY(value)"
          :y2="tickY(value)"
        />
      </g>
      <g class="text-tertiary" :font-size="axisFont">
        <text
          v-for="value in chart.yTicks"
          :key="`ytick-${value}`"
          :x="gutter(32) - 6"
          :y="tickY(value) + axisFont / 3"
          text-anchor="end"
          fill="currentColor"
        >
          {{ Math.round(value) }}
        </text>
      </g>
      <g class="text-tertiary" :font-size="axisFont">
        <text
          v-for="(item, i) in xLabels"
          :key="`xlabel-${i}`"
          :x="item.x"
          :y="height - 6"
          :text-anchor="item.anchor"
          fill="currentColor"
        >
          {{ item.label }}
        </text>
      </g>

      <!-- Soft accent area fill under the line: gives the chart body so
           a sparse series reads as a filled trend rather than a lone
           diagonal in empty space. Fades to transparent toward the
           baseline. -->
      <defs>
        <linearGradient :id="gradientId" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--color-accent)" stop-opacity="0.22" />
          <stop offset="100%" stop-color="var(--color-accent)" stop-opacity="0" />
        </linearGradient>
      </defs>
      <path v-if="chart.areaPath" :d="chart.areaPath" :fill="`url(#${gradientId})`" stroke="none" />

      <!-- Compare-to-prior overlay: the prior equal-length window as a
           faint dashed line, drawn behind the current line so the
           present data stays the primary signal. -->
      <path
        v-if="chart.priorPath"
        :d="chart.priorPath"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
        stroke-dasharray="4,3"
        stroke-linejoin="round"
        stroke-linecap="round"
        class="text-tertiary"
        opacity="0.7"
      />
      <!-- The line itself: smoothed monotone curve with round joins so
           transitions read as gentle rather than angular. -->
      <path
        :d="chart.linePath"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linejoin="round"
        stroke-linecap="round"
        class="text-accent-ui"
      />
      <!-- Endpoint marker anchoring the latest value, with a surface
           halo so it reads cleanly over the line + grid. -->
      <circle v-if="chart.last" :cx="chart.last.x" :cy="chart.last.y" r="4" class="text-surface" fill="currentColor" />
      <circle v-if="chart.last" :cx="chart.last.x" :cy="chart.last.y" r="2.5" class="text-accent-ui" fill="currentColor" />
    </svg>
    </div>
    </component>
  </div>
</template>
