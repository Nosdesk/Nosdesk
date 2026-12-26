<script setup lang="ts">
/**
 * My day as the `agenda` view shape: one day, read as a sequence.
 *
 *   Overdue   today only: open jobs whose due day has passed
 *   Booked    jobs with a time, in time order
 *   Any time  the rest: placed by hand first, then by priority; on
 *             today, also jobs planned for an earlier day and not yet
 *             overdue
 *   No date   today only: open jobs with no date at all
 *
 * Overdue and No date keep in sight what My day listed before it had
 * an order. They are not part of the day's order, so their rows don't
 * drag; giving one a day is done on the ticket.
 *
 * One column, at most 720px wide, on the list area's left edge. The day
 * is the title; the load ("11 jobs, about 8.5 h") follows it. Dragging
 * writes a rank between the new neighbours; a drop into Booked gives the
 * job a time and opens the time field on it; a drop out of Booked clears
 * the time.
 *
 * **The day on a map** (E11). While the workspace draws maps and a job of
 * the day has a pin, the header's map control puts the day beside a map:
 * each placed job is a pin with a numeral, its place in the day's order
 * (Booked, then Any time), and its row leads with the same numeral. The
 * numbers are an order, not a route: nothing is routed, no line joins the
 * pins and no distance is stated. The list stays the list, beside the map
 * on a wide screen and under it on a phone, so planning carries on. With
 * the map off the control isn't drawn, no map mounts and no tile is asked
 * for: the rows' towns say where.
 *
 * The parent owns the day (so its selection follows the jobs on screen)
 * and splits it with `agendaFor`; everything derives from the pool, so the
 * view paints at once and has no loading state.
 */
import { computed, nextTick, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import ContextMenu from '@/components/common/ContextMenu.vue'
import IconButton from '@/components/common/IconButton.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import type { MapPin } from '@/components/location/types'
import { jobKey, parseKey, pinOf } from '@/components/places/placesModel'
import { useJobPins } from '@/composables/useJobPins'
import { useMobileDetection } from '@/composables/useMobileDetection'
import { usePlacesMap } from '@/composables/usePlacesMap'
import TicketDragPreview from '@/components/common/TicketDragPreview.vue'
import type { MenuItem } from '@/components/common/MenuList.vue'
import TimePopover from '@/components/planning/TimePopover.vue'
import type { PopoverAnchor } from '@/composables/popoverAnchor'
import { daysBetweenDays, formatDay, planDay, type Day } from '@nosdesk/core/utils/ticketDates'
import {
  bookPatch,
  loadHours,
  loadMinutes,
  planTime,
  planTimePatch,
  SIZE_MINUTES,
  SIZES,
  sizeOf,
  type Size,
} from '@nosdesk/core/utils/ticketPlan'
import { overlaps, prefillTime, type AgendaPlan } from '@nosdesk/core/sync/views/planOrder'
import type { CardData } from '@nosdesk/core/sync/views/types'
import { dropRanks, useRowReorder, type RowDrop } from '../useRowReorder'
import { useJobPlaceWords } from '@/composables/useJobPlaceWords'
import { openExternalUrl } from '@/platform'
import { isClosed } from '@nosdesk/core/sync/views/calendar'
import AgendaRow from './AgendaRow.vue'

const props = defineProps<{
  /** The day's jobs, split by `agendaFor`. */
  plan: AgendaPlan
  today: Day
  /** The ticket the preview pane is showing, if any. */
  selectedId?: number | null
  /** The list's own row actions, shown under the planning ones. */
  extraMenuItems?: MenuItem[]
}>()

const day = defineModel<Day>('day', { required: true })
/** The day beside its map. The parent keeps it, and gives the day the
 *  room a map needs. */
const onMap = defineModel<boolean>('map', { default: false })

const emit = defineEmits<{
  (e: 'open', id: number): void
  (e: 'patch', id: number, patch: Partial<CardData>): void
  /** The row menu opened on a job, so the parent can fill its items. */
  (e: 'menu-open', id: number): void
  /** One of `extraMenuItems` was chosen. */
  (e: 'menu-action', action: string): void
  /** The map came on screen or left it, so the parent gives the day the
   *  room a map needs, or its reading width back. */
  (e: 'map-shown', shown: boolean): void
}>()

const fluent = useFluent()

// --- The day -----------------------------------------------------------

function shiftDay(by: number): void {
  const date = new Date(`${day.value}T00:00:00Z`)
  date.setUTCDate(date.getUTCDate() + by)
  day.value = date.toISOString().slice(0, 10)
}

const title = computed(() => formatDay(day.value, 'weekdayLongMonthDay'))

const overlapping = computed(() => overlaps(props.plan.booked))
const count = computed(() => props.plan.booked.length + props.plan.anyTime.length)

/** "11 jobs, about 8.5 h": a number to judge the day by, nothing more. */
const load = computed(() => {
  const minutes = loadMinutes([...props.plan.booked, ...props.plan.anyTime])
  return minutes > 0
    ? fluent.$t('plan-day-load-sized', { count: count.value, hours: loadHours(minutes) })
    : fluent.$t('plan-day-load', { count: count.value })
})

/** The first job in Any time that has not been placed by hand, when
 *  placed jobs sit above it: a rule marks where the hand order ends. */
const firstUnplacedId = computed(() => {
  const list = props.plan.anyTime
  const index = list.findIndex((c) => c.rank == null)
  return index > 0 ? list[index].id : null
})

const isToday = computed(() => daysBetweenDays(props.today, day.value) === 0)

const byId = (id: number) =>
  props.plan.booked.find((c) => c.id === id) ??
  props.plan.anyTime.find((c) => c.id === id) ??
  props.plan.overdue.find((c) => c.id === id) ??
  props.plan.undated.find((c) => c.id === id)

/** A job in Any time from an earlier plan day: today's work, but its
 *  time belongs to that day, so it takes no time here. */
const isCarried = (card: CardData) => {
  const d = planDay(card)
  return d != null && d < day.value
}

// --- Places --------------------------------------------------------------

/** Where each job on the page is, read once for the whole list. */
const places = useJobPlaceWords(
  () => [...props.plan.overdue, ...props.plan.booked, ...props.plan.anyTime, ...props.plan.undated].map((c) => c.id),
  { suggestions: true },
)
/** A place only suggested for the job says so: it isn't saved. */
const placeOf = (id: number) => {
  const words = places.value.get(id)
  if (!words?.town) return null
  return words.suggested ? fluent.$t('job-place-suggested', { place: words.town }) : words.town
}

/** The next job: the first of today, in the day's order, that isn't done.
 *  Only today has one. */
const nextId = computed(() => {
  if (!isToday.value) return null
  return [...props.plan.booked, ...props.plan.anyTime].find((c) => !isClosed(c))?.id ?? null
})
/** Its street and maps link, for the row's own line; null without both. */
const nextOf = (id: number) => {
  if (id !== nextId.value) return null
  const words = places.value.get(id)
  return words?.street && words.maps ? { street: words.street, maps: words.maps } : null
}

// --- The day on a map ----------------------------------------------------

const { mapOn, tileSource } = usePlacesMap()
const { isMobile: phone } = useMobileDetection('md')
const { byTicket: jobPlaces, suggestedByTicket } = useJobPins(() => mapOn.value && count.value > 0, {
  suggestions: () => [...props.plan.booked, ...props.plan.anyTime].map((c) => c.id),
})

/** A pin for each job of the day that has one, numbered in the day's
 *  order: Booked by time, then Any time. A job with no pin takes no number,
 *  so the numerals on the map run 1, 2, 3 with none missing. A suggested
 *  place is numbered with the rest, and its pin is drawn as a suggestion. */
const dayPins = computed<MapPin[]>(() => {
  if (!mapOn.value) return []
  const pins: MapPin[] = []
  for (const card of [...props.plan.booked, ...props.plan.anyTime]) {
    const saved = jobPlaces.value.get(card.id)
    const at = saved ?? suggestedByTicket.value.get(card.id)
    const pin = at ? pinOf(jobKey(card.id), card.title, at, at.address, at.city) : null
    if (pin) pins.push({ ...pin, order: pins.length + 1, suggested: !saved })
  }
  return pins
})
const orderById = computed(() => new Map(dayPins.value.map((p) => [parseKey(p.id)!.id, p.order!])))
/** The map is drawn: asked for, and there is a pin to draw. */
const showMap = computed(() => onMap.value && mapOn.value && dayPins.value.length > 0)
/** The row's numeral beside the map: `null` for a job with no pin, and
 *  nothing at all with no map. */
const orderOf = (id: number) => (showMap.value ? (orderById.value.get(id) ?? null) : undefined)
/** Jobs of the day with nowhere to draw them, said under the map's list. */
const unplaced = computed(() => count.value - dayPins.value.length)

const mapSelected = ref<string | null>(null)
const mapHighlighted = ref<string | null>(null)
const isPointed = (id: number) =>
  showMap.value && (mapSelected.value === jobKey(id) || mapHighlighted.value === jobKey(id))
function point(id: number, over: boolean): void {
  if (over) mapHighlighted.value = jobKey(id)
  else if (mapHighlighted.value === jobKey(id)) mapHighlighted.value = null
}
// A pin chosen on the map brings its row into view.
watch(mapSelected, (key) => {
  const id = parseKey(key)?.id
  if (id == null) return
  root.value?.querySelector<HTMLElement>(`[data-row="${id}"]`)?.scrollIntoView({ block: 'nearest' })
})
watch(showMap, (shown) => emit('map-shown', shown), { immediate: true })
watch(day, () => {
  mapSelected.value = null
  mapHighlighted.value = null
})

/** Overdue and No date rows: outside the day's order. */
const isFixed = (id: number) =>
  props.plan.overdue.some((c) => c.id === id) || props.plan.undated.some((c) => c.id === id)

// --- Time and size -----------------------------------------------------

const root = ref<HTMLElement | null>(null)
const gutterOf = (id: number) => () =>
  root.value?.querySelector<HTMLElement>(`[data-row="${id}"] > div`) ?? null

const timeFor = ref<number | null>(null)
const timeCard = computed(() => (timeFor.value != null ? byId(timeFor.value) : undefined))
const timeAnchor = computed<PopoverAnchor>(() => ({
  type: 'element',
  element: timeFor.value != null ? gutterOf(timeFor.value) : () => null,
}))

function setTime(id: number, time: string | null): void {
  const card = byId(id)
  if (!card) return
  emit('patch', id, planTimePatch(card, time))
}

// --- Order -------------------------------------------------------------

function place(id: number, slot: number): void {
  const card = byId(id)
  if (!card) return
  const anyTime = props.plan.anyTime
  const order = anyTime.some((c) => c.id === id) ? anyTime : [...anyTime, card]
  for (const write of dropRanks(order, id, slot)) {
    const patch: Partial<CardData> = { rank: write.rank }
    // Out of Booked: the drop clears the time it had.
    if (write.id === id && props.plan.booked.some((c) => c.id === id)) {
      Object.assign(patch, planTimePatch(card, null))
    }
    emit('patch', write.id, patch)
  }
}

function onDrop(drop: RowDrop): void {
  const card = byId(drop.id)
  if (!card) return
  if (drop.lane === 'any') {
    place(drop.id, drop.slot)
    return
  }
  // Into Booked: the job takes the time the slot suggests, and the time
  // field opens on it to confirm or change. A job carried in from an
  // earlier day moves onto this one with it, in the same write.
  const others = props.plan.booked.filter((c) => c.id !== drop.id)
  emit('patch', drop.id, bookPatch(card, day.value, `${prefillTime(others, drop.slot, card)}:00`))
  void nextTick(() => (timeFor.value = drop.id))
}

const reorder = useRowReorder({
  root: () => root.value,
  onDrop,
  onClick: (id) => emit('open', id),
})

function moveBy(id: number, by: -1 | 1): void {
  const index = props.plan.anyTime.findIndex((c) => c.id === id)
  if (index < 0) return
  const slot = index + by
  if (slot < 0 || slot >= props.plan.anyTime.length) return
  place(id, slot)
  void nextTick(() => root.value?.querySelector<HTMLElement>(`[data-row="${id}"] [data-row-open]`)?.focus())
}

const dragged = computed(() => (reorder.draggedId.value != null ? byId(reorder.draggedId.value) : undefined))

// --- Row menu ----------------------------------------------------------

const menu = ref<{ id: number; x: number; y: number } | null>(null)
const menuOpen = ref(false)

/** The pointer that pressed last anywhere in the day, fixed rows too. */
const lastPointer = ref('mouse')

function openMenu(id: number, event: MouseEvent): void {
  // A long press on a phone lands here too; there it picks the row up.
  const pointer = (event as PointerEvent).pointerType || lastPointer.value
  if (reorder.settling.value || pointer !== 'mouse') return
  menu.value = { id, x: event.clientX, y: event.clientY }
  menuOpen.value = true
  emit('menu-open', id)
}

const PLAN_ACTIONS = new Set(['time', 'clear-time', 'top', 'open-maps', 'size-none', ...SIZES.map((s) => `size-${s}`)])

const menuItems = computed<MenuItem[]>(() => {
  const card = menu.value ? byId(menu.value.id) : undefined
  if (!card) return []
  const carried = isCarried(card)
  // A carried job's time belongs to its old day: here it has none.
  const timed = planTime(card) != null && !carried
  const size = sizeOf(card.estimate_minutes)
  const undated = props.plan.undated.some((c) => c.id === card.id)
  const items: MenuItem[] = []
  // A time needs a day, and only the day's own jobs have a time on it.
  if (!undated && !carried) {
    items.push({ id: 'time', label: fluent.$t(timed ? 'plan-menu-change-time' : 'plan-menu-set-time'), icon: 'clock' })
  }
  if (timed) items.push({ id: 'clear-time', label: fluent.$t('plan-menu-clear-time') })
  else if (!isFixed(card.id) && props.plan.anyTime[0]?.id !== card.id) {
    items.push({ id: 'top', label: fluent.$t('plan-menu-move-top'), icon: 'arrowUp' })
  }
  if (places.value.get(card.id)?.maps) {
    items.push({ id: 'open-maps', label: fluent.$t('location-map-open-in-maps'), icon: 'mapPin' })
  }
  items.push({ id: 'size', label: fluent.$t('plan-size-label'), heading: true, divider: items.length > 0 })
  for (const s of SIZES) {
    items.push({
      id: `size-${s}`,
      label: fluent.$t(`plan-size-${s}`),
      trailing: fluent.$t(`plan-size-length-${s}`),
      checked: size === s,
    })
  }
  items.push({ id: 'size-none', label: fluent.$t('plan-size-none'), checked: size === null })
  const extra = props.extraMenuItems ?? []
  if (extra.length > 0) items.push({ ...extra[0], divider: true }, ...extra.slice(1))
  return items
})

function onMenuSelect(action: string): void {
  const id = menu.value?.id
  menuOpen.value = false
  if (id == null) return
  if (!PLAN_ACTIONS.has(action)) emit('menu-action', action)
  else if (action === 'time') void nextTick(() => (timeFor.value = id))
  else if (action === 'clear-time') setTime(id, null)
  else if (action === 'top') place(id, 0)
  else if (action === 'open-maps') {
    const maps = places.value.get(id)?.maps
    if (maps) void openExternalUrl(maps)
  }
  else {
    const s = action.slice(5)
    emit('patch', id, { estimate_minutes: s === 'none' ? null : SIZE_MINUTES[s as Size] })
  }
}
</script>

<template>
  <div class="flex min-h-0 bg-surface" :class="showMap ? 'flex-col md:flex-row' : 'flex-col'" :data-day-map="showMap ? 'on' : 'off'">
    <!-- The day's map: above the list on a phone, beside it from 768px.
         Mounted only while it shows, so a day read as a list asks for no
         tile. -->
    <div v-if="showMap" class="relative min-h-0 min-w-0 flex-1 md:order-2" data-testid="day-map">
      <LocationMap
        v-model:selected="mapSelected"
        v-model:highlighted="mapHighlighted"
        :pins="dayPins"
        selectable
        :cluster="false"
        :cooperative="false"
        :tile-source="tileSource"
        :inset-bottom="phone ? 16 : 0"
        :label="$t('plan-day-map-label')"
      />
    </div>
  <div
    ref="root"
    class="min-h-0 overflow-y-auto overscroll-contain bg-surface"
    :class="
      showMap
        ? 'relative z-10 max-md:-mt-4 max-md:max-h-[58%] max-md:shrink-0 max-md:rounded-t-2xl max-md:border-t max-md:border-default md:order-1 md:w-[25rem] md:shrink-0 md:border-r md:border-subtle'
        : 'min-w-0 flex-1'
    "
    data-agenda
    @pointerdown.capture="lastPointer = $event.pointerType"
  >
    <div class="flex w-full max-w-[45rem] flex-col pb-8">
      <!-- The day, its load, and the way to another day. -->
      <header class="flex items-start gap-2 px-4 pt-4 pb-1">
        <div class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3">
          <h2 class="text-lg leading-7 font-semibold text-primary">{{ title }}</h2>
          <p v-if="count > 0" class="text-xs leading-5 text-secondary tabular-nums" data-load>{{ load }}</p>
        </div>
        <div class="flex h-7 shrink-0 items-center gap-0.5">
          <button
            v-if="daysBetweenDays(today, day) !== 0"
            type="button"
            class="h-7 rounded-md px-2 text-xs text-secondary transition-colors hover:bg-surface-hover hover:text-primary"
            @click="day = today"
          >{{ $t('plan-day-today') }}</button>
          <!-- The day as a map, or back to the list alone. Drawn only
               while there is a map to show. -->
          <IconButton
            v-if="mapOn && dayPins.length > 0"
            size="sm"
            :icon="showMap ? 'list' : 'mapPin'"
            :label="showMap ? $t('plan-day-show-list') : $t('plan-day-show-map')"
            :aria-pressed="showMap"
            data-testid="day-map-toggle"
            @click="onMap = !showMap"
          />
          <IconButton size="sm" icon="chevronLeft" :label="$t('plan-day-previous')" @click="shiftDay(-1)" />
          <IconButton size="sm" icon="chevronRight" :label="$t('plan-day-next')" @click="shiftDay(1)" />
        </div>
      </header>

      <section v-if="plan.overdue.length > 0" data-section="overdue" :aria-label="$t('tickets-due-overdue')">
        <h3 class="px-4 pt-3 pb-1.5 text-xs font-medium text-tertiary">{{ $t('tickets-due-overdue') }}</h3>
        <ul class="flex flex-col border-t border-subtle/40">
          <AgendaRow
            v-for="card in plan.overdue"
            :key="card.id"
            :card="card"
            :today="today"
            :place="placeOf(card.id)"
            :selected="selectedId === card.id"
            :order="showMap ? null : undefined"
            :time-open="timeFor === card.id"
            fixed
            @open="emit('open', card.id)"
            @open-time="timeFor = timeFor === card.id ? null : card.id"
            @size="(minutes) => emit('patch', card.id, { estimate_minutes: minutes })"
            @menu="(e) => openMenu(card.id, e)"
          />
        </ul>
      </section>

      <p v-if="count === 0" class="px-4 py-3 text-sm text-tertiary">
        {{ isToday ? $t('ticket-list-my-day-nothing-today') : $t('plan-day-empty') }}
      </p>

      <template v-else>
        <section data-lane="booked" :aria-label="$t('plan-section-booked')">
          <h3 class="px-4 pt-3 pb-1.5 text-xs font-medium text-tertiary">{{ $t('plan-section-booked') }}</h3>
          <ul class="flex flex-col border-t border-subtle/40">
            <AgendaRow
              v-for="card in plan.booked"
              :key="card.id"
              :card="card"
              :today="today"
              :place="placeOf(card.id)"
              :next="nextOf(card.id)"
              :order="orderOf(card.id)"
              :pointed="isPointed(card.id)"
              :overlap="overlapping.get(card.id)"
              :selected="selectedId === card.id"
              :lifted="reorder.draggedId.value === card.id"
              :time-open="timeFor === card.id"
              @row-down="(e) => reorder.onRowDown(card.id, e)"
              @open="emit('open', card.id)"
              @open-time="timeFor = timeFor === card.id ? null : card.id"
              @size="(minutes) => emit('patch', card.id, { estimate_minutes: minutes })"
              @menu="(e) => openMenu(card.id, e)"
              @point="(over) => point(card.id, over)"
            />
          </ul>
        </section>

        <section data-lane="any" :aria-label="$t('plan-section-any-time')">
          <h3 class="px-4 pt-4 pb-1.5 text-xs font-medium text-tertiary">{{ $t('plan-section-any-time') }}</h3>
          <ul class="flex flex-col border-t border-subtle/40">
            <template v-for="card in plan.anyTime" :key="card.id">
              <li
                v-if="card.id === firstUnplacedId"
                role="separator"
                class="-mt-px border-t border-strong"
                data-placed-rule
              />
              <AgendaRow
                :card="card"
                :today="today"
                :place="placeOf(card.id)"
                :next="nextOf(card.id)"
                :order="orderOf(card.id)"
                :pointed="isPointed(card.id)"
                :selected="selectedId === card.id"
                :lifted="reorder.draggedId.value === card.id"
                :timeless="isCarried(card)"
                @row-down="(e) => reorder.onRowDown(card.id, e)"
                @grip-down="(e) => reorder.onGripDown(card.id, e)"
                @open="emit('open', card.id)"
                @size="(minutes) => emit('patch', card.id, { estimate_minutes: minutes })"
                @menu="(e) => openMenu(card.id, e)"
                @move="(by) => moveBy(card.id, by)"
                @point="(over) => point(card.id, over)"
              />
            </template>
          </ul>
        </section>
      </template>

      <!-- Beside the map: how many of the day's jobs it can't draw. -->
      <p v-if="showMap && unplaced > 0" class="px-4 pt-3 text-xs text-secondary" data-day-unplaced>
        {{ $t('plan-day-map-unplaced', { count: unplaced }) }}
      </p>

      <section v-if="plan.undated.length > 0" data-section="undated" :aria-label="$t('tickets-due-none')">
        <h3 class="px-4 pt-4 pb-1.5 text-xs font-medium text-tertiary">{{ $t('tickets-due-none') }}</h3>
        <ul class="flex flex-col border-t border-subtle/40">
          <AgendaRow
            v-for="card in plan.undated"
            :key="card.id"
            :card="card"
            :today="today"
            :place="placeOf(card.id)"
            :selected="selectedId === card.id"
            :order="showMap ? null : undefined"
            fixed
            @open="emit('open', card.id)"
            @size="(minutes) => emit('patch', card.id, { estimate_minutes: minutes })"
            @menu="(e) => openMenu(card.id, e)"
          />
        </ul>
      </section>
    </div>

    <!-- Where the drop lands. Rows stay put until it does. -->
    <Teleport to="body">
      <div
        v-if="reorder.line.value"
        class="pointer-events-none fixed z-overlay h-0.5 -translate-y-px rounded-full bg-accent"
        data-drop-line
        :style="{
          top: `${reorder.line.value.top}px`,
          left: `${reorder.line.value.left}px`,
          width: `${reorder.line.value.width}px`,
        }"
      />
    </Teleport>
    <TicketDragPreview
      v-if="dragged && reorder.state.dragPosition"
      :ticket="{
        id: dragged.id,
        number: dragged.number,
        title: dragged.title,
        category: dragged.workflow_state.category,
        assigneeUuid: dragged.assignee_uuid,
        priority: dragged.priority,
      }"
      :position="reorder.state.dragPosition"
    />

    <TimePopover
      :open="timeCard != null"
      :anchor="timeAnchor"
      :time="timeCard ? planTime(timeCard) : null"
      :title="$t('plan-time-title')"
      @update="(time) => timeFor != null && setTime(timeFor, time)"
      @close="timeFor = null"
    />
    <ContextMenu
      :items="menuItems"
      :x="menu?.x ?? 0"
      :y="menu?.y ?? 0"
      :open="menuOpen"
      :label="menu ? $t('plan-menu-aria', { number: String(byId(menu.id)?.number ?? '') }) : undefined"
      @select="onMenuSelect"
      @close="menuOpen = false"
    />
  </div>
  </div>
</template>