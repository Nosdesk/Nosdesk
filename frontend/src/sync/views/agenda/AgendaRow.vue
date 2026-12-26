<script setup lang="ts">
/**
 * One job in My day. A single row for every width, on four alignment
 * lines: the gutter (the time, or the grip of a job with none), the
 * state glyph, the title, and the size column on the right edge.
 *
 * The reference details (number, requester, a deadline on another day)
 * follow the title. Where the row is wide enough they sit beside it in
 * their own columns; where it is not they wrap under it, on the title's
 * line. That is the row's only response to width, and it is the browser's
 * wrap, not a breakpoint.
 *
 * A job with a place says where in the same details: its town, or the
 * site's name. The next job of today alone has a line more, its street
 * and the way to the maps app, so the extra line is itself what says
 * "next".
 *
 * Beside the day's map, a row leads with the numeral its pin carries: the
 * job's place in the day's order among the jobs that have a pin. A job
 * with none keeps the column empty, so the titles stay on one line.
 */
import { computed } from 'vue'
import { useFluent } from 'fluent-vue'
import Icon from '@/components/common/Icon.vue'
import LinkButton from '@/components/common/LinkButton.vue'
import PriorityIndicator from '@/components/common/PriorityIndicator.vue'
import SizeChip from '@/components/planning/SizeChip.vue'
import WorkflowStateGlyph from '@/components/views/WorkflowStateGlyph.vue'
import { openExternalUrl } from '@/platform'
import { useUsersDirectory } from '@/composables/useUsersDirectory'
import { priorityForBadge, priorityLabel } from '@/utils/priorityHelpers'
import { dueChipLabel, dueDay, formatDay, type Day } from '@nosdesk/core/utils/ticketDates'
import { formatWallTime, planTime, toHhmm } from '@nosdesk/core/utils/ticketPlan'
import { endMinutes, separateDueDay } from '@nosdesk/core/sync/views/planOrder'
import type { CardData } from '@nosdesk/core/sync/views/types'

const props = defineProps<{
  card: CardData
  today: Day
  /** The booked job this one starts before the end of. */
  overlap?: CardData
  /** The row the preview pane is showing. */
  selected?: boolean
  /** Being dragged: it stays in place, dimmed, until the drop. */
  lifted?: boolean
  timeOpen?: boolean
  /** A job outside the day's order (Overdue, No date): no grip, and its
   *  deadline shows even when it is the plan day. */
  fixed?: boolean
  /** Shown without its time (a job carried in from an earlier day, whose
   *  time belongs to that day). */
  timeless?: boolean
  /** Where the job is: a town, or a site's name; "Suggested: …" for a
   *  place nobody has saved. */
  place?: string | null
  /** The next job of today: its street and the maps link, on a line of
   *  their own. */
  next?: { street: string; maps: string } | null
  /** Beside the day's map: the numeral on this job's pin, or `null` for a
   *  job with no pin. Absent with no map, and the column isn't drawn. */
  order?: number | null
  /** Its pin is the one chosen or under the pointer on the map. */
  pointed?: boolean
}>()

const emit = defineEmits<{
  (e: 'row-down', event: PointerEvent): void
  (e: 'grip-down', event: PointerEvent): void
  (e: 'open'): void
  (e: 'open-time', anchor: HTMLElement): void
  (e: 'size', minutes: number | null): void
  (e: 'menu', event: MouseEvent): void
  (e: 'move', by: -1 | 1): void
  /** The pointer came over the row, or left it: its pin lifts on the map. */
  (e: 'point', over: boolean): void
}>()

const fluent = useFluent()
const { getUserHandle } = useUsersDirectory()

const time = computed(() => (props.timeless ? null : planTime(props.card)))
const timeLabel = computed(() => (time.value ? formatWallTime(time.value) : ''))
const requester = computed(() =>
  props.card.requester_uuid ? (getUserHandle(props.card.requester_uuid).user.value?.name ?? '') : '',
)

function openMaps(): void {
  if (props.next) void openExternalUrl(props.next.maps)
}

/** A click with no pointer behind it (a screen reader's, or one sent
 *  from the keyboard) opens the job; a pointer's click is the drag
 *  helper's to tell from a drag, except on a fixed row. */
function onClick(event: MouseEvent): void {
  if (props.fixed || event.detail === 0) emit('open')
}

/** "due Fri", only when the deadline is another day than the plan day
 *  (any day, on a fixed row); in the danger color once that day has
 *  passed. */
const due = computed(() => {
  const day = props.fixed ? dueDay(props.card) : separateDueDay(props.card)
  if (!day) return null
  return {
    label: fluent.$t('plan-row-due', {
      day: dueChipLabel(day, props.today, {
        today: fluent.$t('tickets-due-today').toLowerCase(),
        tomorrow: fluent.$t('tickets-due-tomorrow').toLowerCase(),
      }),
    }),
    title: fluent.$t('ticket-detail-scheduling-due-prefix', { date: formatDay(day) }),
    late: day < props.today,
  }
})

const overlapTitle = computed(() =>
  props.overlap
    ? fluent.$t('plan-row-overlap', {
        number: String(props.overlap.number),
        time: formatWallTime(toHhmm(endMinutes(props.overlap))),
      })
    : '',
)

/** The keys that move an Any time row, for assistive tech. */
const moveKeys = computed(() =>
  !props.fixed && !time.value ? 'Alt+Shift+ArrowUp Alt+Shift+ArrowDown' : undefined,
)

/** Keys on the title, the row's open control. */
function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Enter' || event.key === ' ') {
    // The row's own: the list's keys stand down on a handled event.
    event.preventDefault()
    emit('open')
  }
  if (event.altKey && event.shiftKey && (event.key === 'ArrowUp' || event.key === 'ArrowDown')) {
    event.preventDefault()
    emit('move', event.key === 'ArrowUp' ? -1 : 1)
  }
}
</script>

<template>
  <li
    :data-row="card.id"
    class="plan-row plan-row-hold group relative flex items-start gap-3 border-b border-subtle/40 px-4 py-2.5 cursor-pointer transition-colors has-[[data-row-open]:focus-visible]:bg-surface-hover"
    :class="[
      selected ? 'bg-accent/5 hover:bg-accent/10' : pointed ? 'bg-surface-hover' : 'hover:bg-surface-hover',
      lifted && 'opacity-40',
    ]"
    @pointerenter="order != null && emit('point', true)"
    @pointerleave="order != null && emit('point', false)"
    @pointerdown="!fixed && emit('row-down', $event)"
    @click="fixed && emit('open')"
    @contextmenu.prevent="emit('menu', $event)"
  >
    <!-- Gutter and title wrap as one group (`.plan-lead`, main.css). While
         the title keeps fourteen and a half of its own ems beside the
         gutter nothing moves; when it does not (a phone from one stop
         above the designed size), the time goes above the title, on the
         line priority and size already hold, and the title takes the
         row's width. A job with no time closes its gutter to the grip at
         the same point, so no row gets a line for a grip alone. -->
    <!-- The numeral on this job's pin, beside the day's map. An order, not
         a route. -->
    <span
      v-if="order !== undefined"
      class="flex min-h-(--leading-5) w-4 shrink-0 items-center justify-center text-sm font-semibold tabular-nums text-primary"
      data-row-order
    >
      <template v-if="order != null">
        <span aria-hidden="true">{{ order }}</span>
        <span class="sr-only">{{ $t('plan-row-pin', { order }) }}</span>
      </template>
    </span>
    <div class="plan-lead flex min-w-0 flex-1 items-start" :class="time && 'flex-wrap'">
      <!-- Gutter: the time of a booked job, the grip of any other. -->
      <div
        class="flex min-h-(--leading-5) shrink-0 items-center text-xs"
        :class="time ? 'plan-gutter' : fixed ? 'plan-gutter-empty' : 'plan-gutter-closing'"
      >
        <button
          v-if="time"
          type="button"
          class="-mx-1 rounded px-1 text-xs tabular-nums whitespace-nowrap transition-colors hover:bg-surface-alt focus:outline-none focus-visible:ring-2 focus-visible:ring-accent"
          :class="overlap ? 'text-status-warning' : 'text-secondary hover:text-primary'"
          aria-haspopup="dialog"
          :aria-expanded="!!timeOpen"
          :aria-label="$t('plan-row-time-aria', { number: String(card.number), time: timeLabel })"
          :title="overlapTitle || undefined"
          @pointerdown.stop
          @click.stop="emit('open-time', $event.currentTarget as HTMLElement)"
        >
          {{ timeLabel }}<span v-if="overlap" class="sr-only">. {{ overlapTitle }}</span>
        </button>
        <span
          v-else-if="!fixed"
          data-no-drag
          class="plan-grip -mx-1 inline-flex h-5 w-5 cursor-grab items-center justify-center rounded text-tertiary transition-opacity hover:text-secondary active:cursor-grabbing"
          role="img"
          :aria-label="$t('plan-row-move-aria', { number: String(card.number) })"
          @pointerdown.stop="emit('grip-down', $event)"
        >
          <Icon name="grip" size="sm" />
        </span>
      </div>

      <div class="plan-title flex min-w-0 flex-1 items-start gap-3">
        <span class="flex h-(--leading-5) shrink-0 items-center">
          <span class="type-glyph">
            <WorkflowStateGlyph
              :category="card.workflow_state.category"
              :color="card.workflow_state.color"
              :name="card.workflow_state.name"
            />
          </span>
        </span>

        <!-- Title, then the reference details beside or under it. The
             details are one fixed-width group, so beside the title they
             form columns down the list; under it they start on the
             title's line. On a phone the title wraps instead of
             truncating, and so do the details. -->
        <div class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-4 gap-y-0.5">
          <!-- The title is the row's open control: it takes the focus, the
               keys and a screen reader's click. A pointer's press on it still
               drags the row (`data-row-press`). -->
          <button
            type="button"
            data-row-open
            data-row-press
            class="min-w-0 flex-1 basis-64 text-left text-sm leading-5 font-medium text-primary focus:outline-none max-md:[overflow-wrap:anywhere] md:truncate"
            :title="card.title"
            :aria-current="selected ? 'true' : undefined"
            :aria-keyshortcuts="moveKeys"
            @click.stop="onClick"
            @keydown="onKeydown"
          >{{ card.title }}</button>
          <span class="flex min-w-0 shrink grow-0 basis-56 items-baseline gap-3 text-xs leading-5 text-tertiary max-md:grow max-md:flex-wrap max-md:gap-y-0">
            <!-- At the 12px floor on a phone, so medium weight in the
                 secondary colour rather than the smallest and faintest. -->
            <span class="min-w-11 shrink-0 font-mono text-2xs tabular-nums whitespace-nowrap max-md:font-medium max-md:text-secondary">#{{ card.number }}</span>
            <span
              v-if="place"
              class="max-w-[50%] min-w-0 flex-[0_1_auto] max-md:max-w-none max-md:[overflow-wrap:anywhere] md:truncate"
              :title="place"
              data-row-place
            >{{ place }}</span>
            <span class="min-w-0 flex-1 max-md:flex-[0_1_auto] max-md:[overflow-wrap:anywhere] md:truncate">{{ requester }}</span>
            <span
              v-if="due"
              class="shrink-0 whitespace-nowrap"
              :class="due.late && 'text-overdue'"
              :title="due.title"
            >{{ due.label }}</span>
          </span>
          <!-- The next job only: where to go, and the way there. The
               control keeps its own press, so it neither drags nor opens
               the row. -->
          <!-- The street takes the line and the button follows it; in a
               narrow column (the list beside the day's map) the button
               wraps under the street rather than squeezing it. -->
          <div
            v-if="next"
            class="flex basis-full flex-wrap items-center justify-between gap-x-3 gap-y-1 pt-0.5"
            data-row-next
          >
            <span class="min-w-[min(12rem,100%)] flex-1 text-sm leading-5 text-primary [overflow-wrap:anywhere]">{{ next.street }}</span>
            <span class="flex shrink-0 items-center max-md:min-h-11" data-no-drag @pointerdown.stop @click.stop>
              <LinkButton :href="next.maps" size="sm" data-row-maps @click.prevent="openMaps">
                {{ $t('location-map-open-in-maps') }}
              </LinkButton>
            </span>
          </div>
        </div>
      </div>
    </div>

    <!-- The right edge: priority, then size. -->
    <span class="flex min-h-(--leading-5) shrink-0 items-center gap-2">
      <span class="inline-flex min-w-4 justify-center" :title="priorityLabel(card.priority)">
        <span v-if="priorityForBadge(card.priority)" class="type-glyph">
          <PriorityIndicator :priority="priorityForBadge(card.priority)!" size="xs" />
        </span>
      </span>
      <SizeChip
        :minutes="card.estimate_minutes"
        :number="card.number"
        @update="(minutes) => emit('size', minutes)"
      />
    </span>
  </li>
</template>

