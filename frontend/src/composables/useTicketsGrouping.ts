/**
 * Group-by for the tickets table. None / status / due / priority /
 * assignee / sla / cycle. When grouping is active the consumer
 * renders group header rows between buckets; when disabled, the
 * table is flat.
 *
 * Per-view state, persisted to localStorage so each view carries
 * its own grouping preference. Delegates to the generic
 * `useListGrouping<T>` composable for the bucket-and-collapse
 * machinery; this module just declares the ticket-specific axes
 * (status / priority / assignee / sla / cycle) and stable
 * severity orderings.
 */
import { computed, type ComputedRef, type Ref } from 'vue'
import { useUsersDirectory } from '@/composables/useUsersDirectory'
import { translate } from '@/i18n'
import {
  useListGrouping,
  NONE_AXIS_KEY,
  type GroupAxisDef,
  type GroupBucket,
} from '@/composables/useListGrouping'
import type { CardData, Priority } from '@nosdesk/core/sync/views/types'
import { PRIORITY_OPTIONS } from '@nosdesk/core/constants/ticketOptions'
import { priorityLabel } from '@/utils/priorityHelpers'
import { useToday } from '@/composables/useToday'
import { DUE_BUCKETS, dueBucket, type DueBucket } from '@nosdesk/core/utils/ticketDates'
import type { ViewShape } from '@nosdesk/core/sync/views/types'
import { slaNow, useSlaNow } from '@/composables/useSlaState'
import { SLA_BUCKETS, slaBucket } from '@nosdesk/core/sync/views/slaBucket'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'

export type GroupBy =
  | 'none'
  | 'status'
  | 'due'
  | 'priority'
  | 'assignee'
  | 'sla'
  | 'cycle'

/** Re-exported here so existing TicketsTable / TicketsListView
 *  callers keep the same import path. The generic bucket carries
 *  the item array under `items`; tickets call it `cards` for
 *  domain readability. */
export interface TicketGroupBucket extends GroupBucket<CardData> {
  cards: CardData[]
}

export interface UseTicketsGrouping {
  /** The axis in effect. A stored SLA grouping reads as the view's default
   *  while the workspace has no SLA, and comes back with it. */
  groupBy: Readonly<Ref<GroupBy>>
  setGroupBy: (value: GroupBy) => void
  buckets: (cards: ComputedRef<CardData[]>) => ComputedRef<TicketGroupBucket[]>
  toggleCollapsed: (key: string) => void
  isCollapsed: (key: string) => boolean
}

// Stable severity orderings so chips and group headers always
// read top-to-bottom in severity order, regardless of bucket
// label localisation.
const PRIORITY_ORDER: Priority[] = PRIORITY_OPTIONS.map((o) => o.value)

function slaLabel(k: string): string {
  if (k === 'breached') return translate('sla-breached', undefined, 'Breached')
  if (k === 'at-risk') return translate('sla-at-risk', undefined, 'At risk')
  if (k === 'on-track') return translate('sla-on-track', undefined, 'On track')
  if (k === 'paused') return translate('sla-paused', undefined, 'Paused')
  return translate('sla-none', undefined, 'No SLA')
}

/** Whether the tickets list can group on `axis`: SLA's only while the
 *  workspace has SLA (on, with a policy). One rule for the menu and the
 *  grouping in effect. */
export function isTicketGroupAvailable(axis: GroupBy, slaEnabled: boolean): boolean {
  return axis !== 'sla' || slaEnabled
}

/** The axis a view groups on until someone picks another: Due for a
 * view whose shape groups on `due_date` (My day, and saved views
 * made from it), otherwise none. */
export function defaultGroupByFor(shape: Pick<ViewShape, 'group_by'>): GroupBy {
  return shape.group_by.primary === 'due_date' ? 'due' : 'none'
}

function dueBucketLabel(bucket: DueBucket): string {
  const fallback: Record<DueBucket, string> = {
    overdue: 'Overdue',
    today: 'Today',
    tomorrow: 'Tomorrow',
    'this-week': 'This week',
    later: 'Later',
    none: 'No date',
  }
  return translate(`tickets-due-${bucket}`, undefined, fallback[bucket])
}

export function useTicketsGrouping(
  getViewId: () => string,
  getDefaultGroupBy: () => GroupBy = () => 'none',
): UseTicketsGrouping {
  const { getUser } = useUsersDirectory()
  const today = useToday()
  const { slaEnabled } = useWorkspaceCapabilities()
  useSlaNow()

  const axes: GroupAxisDef<CardData>[] = [
    {
      key: 'status',
      labelKey: 'views-display-menu-group-status',
      bucketFor: (card) => ({
        key: `status:${card.workflow_state.id}`,
        label: card.workflow_state.name,
      }),
    },
    {
      key: 'due',
      labelKey: 'views-display-menu-group-due',
      bucketFor: (card) => {
        const bucket = dueBucket(card, today.value)
        return { key: `due:${bucket}`, label: dueBucketLabel(bucket) }
      },
      sortBy: (bucketKey) => DUE_BUCKETS.indexOf(bucketKey.replace('due:', '') as DueBucket),
    },
    {
      key: 'priority',
      labelKey: 'views-display-menu-group-priority',
      bucketFor: (card) => ({
        key: `priority:${card.priority}`,
        label: priorityLabel(card.priority),
      }),
      sortBy: (bucketKey) => {
        const v = bucketKey.replace('priority:', '') as Priority
        const idx = PRIORITY_ORDER.indexOf(v)
        return idx === -1 ? 999 : idx
      },
    },
    {
      key: 'assignee',
      labelKey: 'views-display-menu-group-assignee',
      bucketFor: (card) => {
        const uuid = card.assignee_uuid ?? '__unassigned'
        const u = card.assignee_uuid ? getUser(card.assignee_uuid).value : null
        return {
          key: `assignee:${uuid}`,
          label:
            u?.name ??
            (card.assignee_uuid
              ? translate('filter-assignee-loading', undefined, 'Loading…')
              : translate('filter-assignee-unassigned', undefined, 'Unassigned')),
        }
      },
    },
    {
      key: 'sla',
      labelKey: 'views-display-menu-group-sla',
      // The card's `slaBucket`, as its chip and row colour read it.
      bucketFor: (card) => {
        const k = slaBucket(card, slaNow())
        return { key: `sla:${k}`, label: slaLabel(k) }
      },
      sortBy: (bucketKey) => {
        const v = bucketKey.replace('sla:', '') as (typeof SLA_BUCKETS)[number]
        const idx = SLA_BUCKETS.indexOf(v)
        return idx === -1 ? 999 : idx
      },
    },
    {
      key: 'cycle',
      labelKey: 'views-display-menu-group-cycle',
      bucketFor: (card) => {
        const cid = card.cycle_id ?? '__no_cycle'
        return {
          key: `cycle:${cid}`,
          label: card.cycle_id
            ? translate('filter-cycle-option', { id: card.cycle_id }, `Cycle #${card.cycle_id}`)
            : translate('tickets-grouping-no-cycle', undefined, 'No cycle'),
        }
      },
    },
  ]

  const base = useListGrouping<CardData>({
    axes,
    storageNamespace: 'tickets',
    getViewId,
    // `translate` runs through the same Fluent bundle as
    // `fluent.$t`; using it here lets the composable be called
    // from contexts where useFluent() isn't reachable (eg. a
    // light-weight test harness).
    t: (key, args) => translate(key, args, key),
    getDefaultGroupBy: () => getDefaultGroupBy(),
    isAxisAvailable: (key) => isTicketGroupAvailable(key as GroupBy, slaEnabled.value),
  })

  // Adapter: tickets historically returned buckets with `cards`
  // (domain-friendly) instead of the generic `items`. Keep that
  // shape so TicketsTable / TicketsListView keep working
  // unchanged; the generic `items` is also populated.
  function buckets(
    cards: ComputedRef<CardData[]>,
  ): ComputedRef<TicketGroupBucket[]> {
    const generic = base.buckets(cards)
    return computed<TicketGroupBucket[]>(() =>
      generic.value.map((b) => ({
        key: b.key,
        label: b.label,
        items: b.items,
        cards: b.items,
      })),
    )
  }

  return {
    groupBy: base.groupBy as Readonly<Ref<GroupBy>>,
    setGroupBy: (value) => base.setGroupBy(value === 'none' ? NONE_AXIS_KEY : value),
    buckets,
    toggleCollapsed: base.toggleCollapsed,
    isCollapsed: base.isCollapsed,
  }
}
