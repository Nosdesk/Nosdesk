<script setup lang="ts">
/**
 * One entry of an asset's timeline, whatever its source.
 *
 * Every entry sits on the card's lines: the date at the left edge, a
 * narrow gutter, the text, and a figure or action at the right edge. It
 * has a main line and, when there is more to say, one line of facts
 * joined by middle dots.
 *
 * The gutter holds one kind of mark: the lifecycle state the asset moved
 * to, in the icon and colour that state has everywhere else in the app.
 * It appears on the entry that tells of the move, whatever its source (a
 * status change, the loan that put it On loan, the repair record that
 * moved it to In repair), and nowhere else. Read down the gutter and you
 * have the asset's status history; the rows between are the work.
 *
 * A field change (the `field` source, admins only) reads as the fields it
 * changed, "Location and Primary user changed", with each change a fact:
 * "Location: Studio A → Studio B".
 *
 * Words carry the kind ("Lent to Sam Okafor", "Moved to In service"), and
 * weight carries the hierarchy: a record's main line is medium and
 * primary, everything else regular and secondary.
 *
 * The row is not a button: the main line is, stretched over the row, so
 * the links and the Complete action inside it stay real controls.
 */
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useFluent } from 'fluent-vue'
import Icon from '@/components/common/Icon.vue'
import { useUsersDirectory } from '@/composables/useUsersDirectory'
import { assetStatusLabel } from '@/utils/assetStatusMeta'
import { formatMoney } from '@nosdesk/core/utils/money'
import { ticketRoute, ticketRouteById } from '@nosdesk/core/utils/ticketRoutes'
import { numberForTicketId, titleForTicketId } from '@/composables/useTicketNumberLookup'
import { ticketLabel } from '@/utils/ticketNumbers'
import type { Asset, AssetMove, AssetRecordType, AssetTimelineEntry, AssetTimelineTicket } from '@nosdesk/core/types/asset'
import {
  dayOf,
  fieldChangeText,
  fieldChangesTitle,
  formatClock,
  formatDay,
  outcomeCategory,
  outcomeName,
  placeLeaf,
  readings,
  recordedLater,
  statusMark,
  typeName,
} from './assetTimeline'

const props = defineProps<{
  entry: AssetTimelineEntry
  /** The entry's record type, for a record or replacement. */
  type?: AssetRecordType
  /** The tag of the asset the entry is on, when it is a predecessor's. */
  predecessorTag?: string | null
  /** The asset that replaced this one, on the record that says so. */
  replacedBy?: Pick<Asset, 'id' | 'name' | 'asset_tag'> | null
  /** Staff may complete an open record from its row. */
  canEdit?: boolean
  /** Briefly marked after a save. */
  highlighted?: boolean
  /** The list is filtered to one record type, so rows needn't repeat it. */
  hideType?: boolean
  /** The record's linked ticket, said on the record instead of on a row
   *  of its own. */
  ticket?: AssetTimelineTicket | null
  /** The lifecycle state the asset moved to with this entry, if it moved:
   *  the entry's mark. A record or a loan carries it when the status
   *  change is folded into it. */
  movedTo?: string | null
  /** On the "Added to Nosdesk" marker: the state an import created the
   *  asset in, when the arrival was an import. */
  importedTo?: string | null
  /** On a stand-in's entry: the move of this asset made with it (away for
   *  repair, into the original's place, or back), which the row tells
   *  instead of a row of its own. */
  placeMove?: AssetMove | null
}>()

const emit = defineEmits<{
  open: [recordId: number]
  complete: [recordId: number]
}>()

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
const { getUserHandle } = useUsersDirectory()

function person(uuid: string | null | undefined): string | null {
  if (!uuid) return null
  return getUserHandle(uuid).user.value?.name ?? null
}

const record = computed(() => (props.entry.source === 'record' ? props.entry.data : null))
const isOpen = computed(() => record.value !== null && record.value.completed_on === null)

/** The id of the record a click on this entry opens, if any. */
const opensRecord = computed<number | null>(() => {
  const e = props.entry
  if (e.source === 'record') return e.data.id
  if (e.source === 'replacement') return e.data.record_id
  return null
})

const title = computed(() => {
  const e = props.entry
  switch (e.source) {
    case 'record':
      return e.data.summary ?? typeName(t, props.type, e.data.record_type)
    case 'status':
      // The event an import writes for each asset it creates.
      if (!e.data.from_status && typeof e.data.metadata?.import_job_id === 'string') {
        return t('asset-lifecycle-timeline-imported', { to: assetStatusLabel(t, e.data.to_status) })
      }
      return t('asset-timeline-status-moved', { status: assetStatusLabel(t, e.data.to_status) })
    case 'loan': {
      const name = person(e.data.borrower_user_uuid) ?? t('asset-timeline-someone')
      if (e.kind === 'returned') return t('asset-timeline-loan-returned', { name })
      return e.data.due_back
        ? t('asset-timeline-loan-lent-due', { name, date: formatDay(e.data.due_back, 'monthDay') })
        : t('asset-timeline-loan-lent', { name })
    }
    case 'ticket':
      return e.data.title ?? t('asset-timeline-ticket-untitled')
    case 'replacement': {
      const other = e.data.other_asset
      const name = other ? (other.asset_tag ?? other.name) : t('asset-timeline-replacement-gone')
      return e.kind === 'replaces'
        ? t('asset-timeline-replaces', { name })
        : t('asset-timeline-replaced-by', { name })
    }
    case 'field':
      return fieldChangesTitle(t, e.data.changes)
    case 'move':
      // Where it went, by name. A place is named, never a street address.
      return e.data.to?.label
        ? t('asset-timeline-move-to', { place: e.data.to.label })
        : t('asset-timeline-move-nowhere')
    case 'standin': {
      // One span, written as a sentence turned to face this asset: the
      // original left and something stands in; the stand-in stands in for
      // it; then each went back.
      const span = e.data
      const move = props.placeMove ?? null
      const original = span.original.name ?? `#${span.original.id}`
      const standin = span.standin?.name ?? span.standin_label ?? t('asset-timeline-someone')
      const back = placeLeaf(move?.to?.label)
      if (e.kind === 'started') {
        if (span.role === 'standin') return t('asset-timeline-standin-for', { original })
        return move?.reason === 'repair'
          ? t('asset-standin-timeline-left-for-repair', { standin })
          : t('asset-timeline-standin-started', { standin })
      }
      if (span.end_reason === 'became_replacement') {
        return span.role === 'standin'
          ? t('asset-standin-timeline-became-replacement', { original })
          : t('asset-standin-timeline-replaced-by-standin', { standin })
      }
      if (span.end_reason === 'cancelled') return t('asset-standin-timeline-cancelled')
      if (!back) return t('asset-timeline-standin-ended')
      return span.role === 'standin'
        ? t('asset-standin-timeline-ended-returned', { place: back })
        : t('asset-standin-timeline-returned-ended', { place: back })
    }
    default:
      if (e.kind === 'purchased') return t('asset-timeline-marker-purchased')
      return props.importedTo
        ? t('asset-lifecycle-timeline-imported', { to: assetStatusLabel(t, props.importedTo) })
        : t('asset-timeline-marker-added')
  }
})

interface Fact {
  key: string
  text: string
  /** `state` for work in progress, `failed` for an outcome that failed,
   *  `quiet` for a note about the record itself. */
  tone?: 'state' | 'failed' | 'quiet'
  /** A route the fact links to. */
  to?: string
  /** Hover text, for a link whose label is a number or a tag. */
  hint?: string
  /** Kept to one line, cut short, with the whole text as its hint. */
  clip?: boolean
}

/** The ticket a move or a stand-in was for, as a link: staff only. */
function pushTicket(out: Fact[], ticketId: number | null): void {
  if (!ticketId || !props.canEdit) return
  const number = numberForTicketId(ticketId)
  const text = number !== undefined ? ticketLabel(number, titleForTicketId(ticketId)) : `#${ticketId}`
  out.push({
    key: 'ticket',
    text,
    to: number !== undefined ? ticketRoute(number) : ticketRouteById(ticketId),
    hint: text,
    clip: true,
  })
}

/** The line under the main one: short facts, in a fixed order. */
const facts = computed<Fact[]>(() => {
  const e = props.entry
  const out: Fact[] = []
  if (props.predecessorTag) out.push({ key: 'asset', text: props.predecessorTag })

  if (e.source === 'record') {
    const r = e.data
    if (r.summary !== null && !props.hideType) {
      out.push({ key: 'type', text: typeName(t, props.type, r.record_type) })
    }
    if (isOpen.value) {
      out.push({ key: 'state', text: t('asset-timeline-in-progress'), tone: 'state' })
      const back = r.attributes.expected_return
      if (typeof back === 'string' && back) {
        out.push({ key: 'back', text: t('asset-timeline-expected-back', { date: formatDay(back, 'monthDay') }) })
      }
    } else if (r.outcome) {
      out.push({
        key: 'outcome',
        text: outcomeName(t, props.type, r.outcome),
        tone: outcomeCategory(props.type, r.outcome) === 'not_done' ? 'failed' : undefined,
      })
    }
    const doneBy = r.vendor ?? person(r.performed_by_uuid)
    if (doneBy) out.push({ key: 'by', text: doneBy })
    if (r.reference) out.push({ key: 'reference', text: r.reference })
    if (r.cost && isOpen.value && props.canEdit) {
      out.push({ key: 'cost', text: formatMoney(r.cost.amount, r.cost.currency) })
    }
    for (const reading of readings(props.type, r)) out.push({ key: `reading-${reading}`, text: reading })
    const ticket = props.ticket
    if (ticket?.number !== undefined) {
      const text = ticketLabel(ticket.number, titleForTicketId(ticket.id) ?? ticket.title)
      out.push({ key: 'ticket', text, to: ticketRoute(ticket.number), hint: text, clip: true })
    }
    if (props.movedTo) {
      out.push({ key: 'moved', text: t('asset-timeline-moved-to', { status: assetStatusLabel(t, props.movedTo) }) })
    }
    if (r.files.length) out.push({ key: 'files', text: t('asset-timeline-files', { count: r.files.length }) })
    if (props.replacedBy) {
      out.push({
        key: 'replaced',
        text: t('asset-timeline-replaced-by-fact', { name: props.replacedBy.asset_tag ?? props.replacedBy.name }),
        to: `/assets/${props.replacedBy.id}`,
        hint: props.replacedBy.name,
      })
    }
    if (recordedLater(e)) {
      const date = formatDay(dayOf(e.recorded_at))
      out.push({
        key: 'recorded',
        text:
          r.source === 'import'
            ? t('asset-timeline-imported-fact', { date })
            : t('asset-timeline-recorded-fact', { date }),
        tone: 'quiet',
      })
    }
  } else if (e.source === 'status') {
    if (e.data.reason) out.push({ key: 'reason', text: e.data.reason })
    // Who moved it and the ticket it was moved for: staff only.
    if (props.canEdit) {
      const actor = person(e.data.actor_uuid)
      if (actor) out.push({ key: 'actor', text: actor })
      const ticketId = e.data.ticket_id
      if (ticketId) {
        const number = numberForTicketId(ticketId)
        const text = number !== undefined ? ticketLabel(number, titleForTicketId(ticketId)) : `#${ticketId}`
        out.push({
          key: 'ticket',
          text,
          to: number !== undefined ? ticketRoute(number) : ticketRouteById(ticketId),
          hint: text,
          clip: true,
        })
      }
    }
    // The disposal written with the move, said on it.
    const disposal = e.data.disposal
    if (disposal) {
      out.push({
        key: 'method',
        text: t('asset-timeline-fact', {
          label: t('asset-disposal-method'),
          value: t(`asset-disposal-method-${disposal.sanitization_method}`),
        }),
      })
      if (disposal.data_bearing) out.push({ key: 'bearing', text: t('asset-disposal-data-bearing') })
      if (disposal.itad_vendor) out.push({ key: 'itad', text: disposal.itad_vendor })
      if (disposal.notes) out.push({ key: 'notes', text: disposal.notes, tone: 'quiet' })
    }
  } else if (e.source === 'ticket') {
    if (e.data.closed_at) {
      out.push({ key: 'closed', text: t('asset-timeline-ticket-closed', { date: formatDay(dayOf(e.data.closed_at)) }) })
    } else if (e.data.state) {
      out.push({ key: 'state', text: e.data.state.name })
    }
  } else if (e.source === 'replacement') {
    if (e.data.other_asset?.asset_tag) out.push({ key: 'name', text: e.data.other_asset.name })
  } else if (e.source === 'move') {
    if (e.data.from?.label) {
      out.push({ key: 'from', text: t('asset-timeline-move-from-fact', { place: e.data.from.label }) })
    }
    if (e.data.sets_home) out.push({ key: 'usual', text: t('asset-timeline-move-usual-fact') })
    pushTicket(out, e.data.ticket_id)
    if (e.data.note) out.push({ key: 'note', text: e.data.note, tone: 'quiet' })
  } else if (e.source === 'standin') {
    const span = e.data
    const move = props.placeMove ?? null
    if (e.kind === 'started') {
      // The original's trip, "Studio B → Workshop"; else where the
      // stand-in stands.
      const from = placeLeaf(move?.from?.label)
      const to = move?.to?.label ?? null
      if (span.role !== 'standin' && from && to) {
        out.push({ key: 'route', text: t('asset-standin-timeline-route', { from, to }) })
      } else if (span.place?.label) {
        out.push({ key: 'place', text: span.place.label })
      }
    } else {
      // The other side, named, on the end: what stood in, or what for.
      const other = span.role === 'standin' ? span.original : span.standin
      const name = other?.name ?? (span.role === 'standin' ? null : span.standin_label)
      if (name) out.push({ key: 'other', text: name, to: other ? `/assets/${other.id}` : undefined })
      out.push({ key: 'days', text: t('asset-timeline-standin-days', { count: span.days }) })
    }
    pushTicket(out, span.ticket_id)
  } else if (e.source === 'field') {
    const names = e.data.names
    for (const change of e.data.changes) {
      out.push({ key: `field-${change.attribute ? 'attr' : 'col'}-${change.field}`, text: fieldChangeText(t, change, names, person) })
    }
    const actor = names.users[e.actor_uuid ?? ''] ?? person(e.actor_uuid)
    if (actor) out.push({ key: 'actor', text: actor, tone: 'quiet' })
  }
  return out
})

const cost = computed(() =>
  record.value?.cost ? formatMoney(record.value.cost.amount, record.value.cost.currency) : null,
)

/** The state this entry moved the asset to, as its gutter mark. */
const mark = computed(() => {
  if (!props.movedTo) return null
  const meta = statusMark(props.movedTo)
  return { icon: meta.icon, colorClass: meta.colorClass, label: t(meta.labelKey) }
})

/** Open work a viewer can complete: Complete takes the right edge, and a
 *  cost moves to the facts. */
const completable = computed(() => isOpen.value && !!props.canEdit)
const hasAside = computed(() => cost.value !== null || completable.value)

const dateText = computed(() => formatDay(props.entry.day, 'monthDay'))
/** The full date, and the time when it is known, for the date's tooltip. */
const whenTitle = computed(() => {
  const day = formatDay(props.entry.day)
  return props.entry.at ? `${day}, ${formatClock(props.entry.at)}` : day
})

/** Where the main line goes when it is a link rather than a record. */
const titleRoute = computed(() => {
  const e = props.entry
  if (e.source === 'ticket' && e.data.number !== undefined) return ticketRoute(e.data.number)
  if (e.source === 'replacement' && e.kind === 'replaces' && e.data.other_asset) {
    return `/assets/${e.data.other_asset.id}`
  }
  return null
})

const TONE: Record<NonNullable<Fact['tone']>, string> = {
  // Accent is kept for what can be clicked; a state is said in weight.
  state: 'font-medium text-primary',
  failed: 'text-status-error',
  quiet: 'text-tertiary',
}
</script>

<template>
  <li
    :data-entry="entry.key"
    class="relative transition-colors duration-700"
    :class="[opensRecord !== null && !titleRoute ? 'hover:bg-surface-hover/50' : '', highlighted ? 'bg-accent-muted' : '']"
  >
    <!-- The card's one grid: date, text, figure. The facts run under
         the figure too, so they get the row's full width. -->
    <div class="timeline-grid py-1.5">
      <time class="text-xs leading-5 text-tertiary tabular-nums whitespace-nowrap" :title="whenTitle">{{ dateText }}</time>

      <!-- 14px, the size of the text beside it, in the state's colour. -->
      <span
        v-if="mark"
        class="h-5 flex items-center"
        :class="mark.colorClass"
        role="img"
        :aria-label="mark.label"
        :title="mark.label"
      >
        <span class="w-3.5 h-3.5 flex"><Icon :name="mark.icon" class="w-full h-full" /></span>
      </span>
      <span v-else aria-hidden="true" />

      <p
        class="min-w-0 text-sm leading-5 [overflow-wrap:anywhere]"
        :class="[record ? 'font-medium text-primary' : 'text-secondary', hasAside ? '' : 'tl-text']"
      >
        <!-- Two lines at most; the record view has the rest. -->
        <button
          v-if="opensRecord !== null && !titleRoute"
          type="button"
          class="text-left line-clamp-2 after:absolute after:inset-0 focus:outline-none focus-visible:underline"
          @click="emit('open', opensRecord)"
        >{{ title }}</button>
        <RouterLink v-else-if="titleRoute" :to="titleRoute" class="hover:text-primary hover:underline">
          <template v-if="entry.source === 'ticket'"><span class="tabular-nums">#{{ entry.data.number }}</span>&nbsp;</template>{{ title }}
        </RouterLink>
        <template v-else>{{ title }}</template>
      </p>

      <!-- The right edge: what it cost, or the one thing to do. -->
      <div v-if="hasAside" class="text-sm leading-5 whitespace-nowrap text-right">
        <span v-if="!completable" class="tabular-nums text-primary">{{ cost }}</span>
        <button
          v-else-if="record"
          type="button"
          class="relative z-10 font-medium text-accent hover:underline pointer-coarse:after:absolute pointer-coarse:after:-inset-3"
          @click="emit('complete', record.id)"
        >{{ t('asset-timeline-complete') }}</button>
      </div>

      <p v-if="facts.length > 0" class="tl-text min-w-0 text-xs leading-5 text-secondary [overflow-wrap:anywhere]">
        <template v-for="(fact, i) in facts" :key="fact.key">
          <span v-if="i > 0" class="text-tertiary" aria-hidden="true"> · </span>
          <RouterLink
            v-if="fact.to"
            :to="fact.to"
            :title="fact.hint"
            class="relative z-10 underline decoration-strong underline-offset-2 hover:text-primary hover:decoration-current pointer-coarse:after:absolute pointer-coarse:after:-inset-2.5"
            :class="fact.clip ? 'inline-flex max-w-full align-bottom' : undefined"
          ><span v-if="fact.clip" class="truncate">{{ fact.text }}</span><template v-else>{{ fact.text }}</template></RouterLink>
          <span v-else :class="fact.tone ? TONE[fact.tone] : undefined">{{ fact.text }}</span>
        </template>
      </p>
    </div>
  </li>
</template>
