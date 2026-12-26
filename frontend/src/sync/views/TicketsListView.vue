<script setup lang="ts">
/**
 * Tickets list — workspace-wide table fed by the sync engine.
 *
 * Shell only. The route component wires the subscription, derives
 * the card list from the sync pool, and composes the state
 * composables (view resolution, filters, summary, grouping, sort,
 * columns, density) with the child components (header, table,
 * calendar fork).
 *
 * Card pipeline:
 *   1. allCards   — full denormalised set from the sync pool
 *   2. afterView  — view's structural filter applied
 *   3. afterChip  — header pill filters applied
 *   4. sorted     — final ordering (or grouped buckets)
 *
 * The header reads from `afterView` (not `sorted`) so its
 * derived option lists (assignee chips, etc.) don't shrink as
 * filters are added — chips would self-erase otherwise. Summary
 * stats also read from afterView, so "12 open" describes the
 * queue itself, not the temporarily filtered slice.
 *
 * Keyboard:
 *   /  — open AddFilterMenu pre-selected to the Title facet
 */
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'

// Named so <KeepAlive :include> in App.vue can cache this list as a swipe-back
// target (scroll + state preserved when returning from a ticket).
defineOptions({ name: 'TicketsListView' })
import { useFluent } from 'fluent-vue'
import { useCreateTicketAction } from '@/composables/useCreateTicketAction'
import { useWorkspaceGroupSubscription } from '@/sync/useWorkspaceGroup'
import { useSyncTicketsStore } from '@/sync/stores/tickets'
import { useAuthStore } from '@/stores/auth'
import { useSavedViewsStore } from '@/stores/savedViews'
import { buildPredicate } from '@nosdesk/core/sync/views/filter'
import { toCardData } from './cardData'
import { ALL_ACTIVE_VIEW, MY_DAY_VIEW, MY_OPEN_VIEW, showsHeldRequests } from '@nosdesk/core/sync/views/builtinViews'
import { isHeldForApproval } from '@nosdesk/core/sync/views/heldForApproval'
import { fallsThroughToAllActive } from '@nosdesk/core/sync/views/fallThrough'
import type { CardData, Priority } from '@nosdesk/core/sync/views/types'
import {
  calendarOverlaysService,
  type CalendarOverlayEntry,
} from '@nosdesk/core/services/calendarOverlaysService'
import CalendarView from './calendar/CalendarView.vue'
import type { CalendarOverlay } from './calendar/calendarTypes'
import { slaCalendarOverlays } from './calendar/slaOverlays'
import AgendaView from './agenda/AgendaView.vue'
import { agendaFor, MANUAL_SORT } from '@nosdesk/core/sync/views/planOrder'
import TicketsHeader from '@/components/views/TicketsHeader.vue'
import TicketsTable from '@/components/views/TicketsTable.vue'
import TicketsCardList from '@/components/views/TicketsCardList.vue'
import PullToRefresh from '@/components/common/PullToRefresh.vue'
import TicketPreviewPane from '@/components/views/TicketPreviewPane.vue'
import SavedViewEditorModal from '@/components/views/SavedViewEditorModal.vue'
import SaveViewModal from '@/components/views/SaveViewModal.vue'
import type { SavedView } from '@/services/savedViewsService'
import { savedFilterFor, useTicketsViewResolution } from '@/composables/useTicketsViewResolution'
import { useTicketsListRoute } from '@/composables/useTicketsListRoute'
import { ticketListLink } from '@/utils/ticketListLink'
import { useTicketsSort } from '@/composables/useTicketsSort'
import { useTicketsColumns } from '@/composables/useTicketsColumns'
import { useTicketsDensity } from '@/composables/useTicketsDensity'
import {
  useTicketsFilters,
  type FilterFacet,
  type SlaFilter,
} from '@/composables/useTicketsFilters'
import { defaultGroupByFor, useTicketsGrouping } from '@/composables/useTicketsGrouping'
import { useToday } from '@/composables/useToday'
import { useCalendarRange } from '@/composables/useCalendarRange'
import { planningTimezone, type Day } from '@nosdesk/core/utils/ticketDates'
import { useTicketsSummary } from '@/composables/useTicketsSummary'
import { useSplitView } from '@/composables/useSplitView'
import { useDragGesture } from '@/composables/useDragGesture'
import { useBulkSelection } from '@/composables/useBulkSelection'
import { useWorkflowStatesStore } from '@nosdesk/core/stores/workflowStates'
import TicketsBulkBar from '@/components/views/TicketsBulkBar.vue'
import ContextMenu from '@/components/common/ContextMenu.vue'
import type { MenuItem } from '@/components/common/ContextMenu.vue'
import UserSelectionModal from '@/components/UserSelectionModal.vue'
import MergeTicketsDialog, {
  type MergeDialogTicket,
} from '@/components/ticketComponents/MergeTicketsDialog.vue'
import { useClipboard } from '@/composables/useClipboard'
import { useFlagTicketMutation } from '@/composables/useKnowledgeGaps'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { usePageActionsStore } from '@nosdesk/core/stores/pageActions'
import FirstTicketsState from '@/components/views/FirstTicketsState.vue'
import TicketsListNotice from '@/components/views/TicketsListNotice.vue'
import Button from '@/components/common/Button.vue'
import { onScopeDispose } from 'vue'
import { useTicketSelection } from '@/composables/useTicketSelection'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'
import { FACET_ORDER } from '@/components/views/filterFacets'
import { TICKET_COLUMNS } from '@nosdesk/core/sync/views/ticketColumns'
import { slaNow } from '@/composables/useSlaState'
import { shareableTicketUrl } from '@/utils/shareUrl'
import { pooledTicketNumber, ticketNumber, ticketPathForId, ticketRoute } from '@/utils/ticketNumbers'
import { mergeDestination } from '@/utils/mergeDestination'

const router = useRouter()
const fluent = useFluent()
const t = (k: string, args?: Record<string, string | number>) => fluent.$t(k, args)
const ticketsStore = useSyncTicketsStore()
const authStore = useAuthStore()
const savedViewsStore = useSavedViewsStore()

// Subscribe to the active workspace's sync group (re-subscribes on switch) and
// load that workspace's saved views once its bootstrap settles.
const {
  populated,
  failed: loadFailed,
  retry: retryLoad,
} = useWorkspaceGroupSubscription(() => savedViewsStore.ensureLoaded(null))

// The URL names the view and its chips; links land here through
// `ticketListLink`, on a fresh or a cached list alike.
const filters = useTicketsFilters()
const listRoute = useTicketsListRoute(filters)
const { activeView, resolution, tabItems, overflowItems, allViewItems, selectViewById } =
  useTicketsViewResolution(listRoute)
const { sortField, sortDir, setSort, toggleSort, applySort } = useTicketsSort(activeView)
const {
  visibleColumnIds,
  visibleColumns,
  layoutDirty,
  canSaveLayoutToView,
  layout,
  toggleColumn,
  resetColumns,
  saveLayoutToView,
  colStyle,
} = useTicketsColumns(activeView)
const { density, setDensity, rowClass, cellPadding } = useTicketsDensity()

const workflowStatesStore = useWorkflowStatesStore()
const grouping = useTicketsGrouping(
  () => activeView.value.id,
  () => defaultGroupByFor(activeView.value.shape),
)
const splitView = useSplitView()
const capabilities = useWorkspaceCapabilities()

// Filter facet list, gated by workspace capabilities. Currently
// this just hides 'sla' when no policies exist; future flags
// (eg. 'cycle' if cycles are disabled per-workspace) join the
// same filter chain.
const facetOrder = computed(() =>
  FACET_ORDER.filter((f) => f !== 'sla' || capabilities.slaEnabled.value),
)

// Columns the DisplayMenu's Properties picker offers. Same gating
// principle as facetOrder. We don't filter the active visible set
// here; useTicketsColumns owns that. The picker simply doesn't
// list disabled-feature columns so the user can't toggle them on
// only to see "-" in every row.
const availableColumns = computed(() =>
  TICKET_COLUMNS.filter((c) => c.id !== 'sla' || capabilities.slaEnabled.value),
)

// ---------------------------------------------------------------
// Card pipeline.
// ---------------------------------------------------------------
const allTickets = ticketsStore.all()

// A workspace that holds waiting requests back keeps them out of the working
// queues until they're approved (see `showsHeldRequests`). A saved copy of a
// built-in holds them as its built-in does.
const heldContext = computed(() => ({ approvalsHeld: capabilities.approvalsHeld.value }))
const viewShowsHeld = computed(() =>
  showsHeldRequests(activeView.value.baseViewId ?? activeView.value.id),
)

const allCards = computed<CardData[]>(() => {
  const out: CardData[] = []
  for (const t of allTickets.value) {
    const card = toCardData(t)
    if (!card) continue
    if (!viewShowsHeld.value && isHeldForApproval(card, heldContext.value)) continue
    out.push(card)
  }
  return out
})

/**
 * Smart fall-through: when the resolved view is `MY_OPEN` (or My
 * day) and nothing open is assigned to you, but `ALL_ACTIVE` does
 * have rows, render
 * ALL_ACTIVE's filter instead. The active-view picker / URL
 * doesn't change — this is purely a render-time deflection so an
 * agent with no assignments yet never lands on a blank screen
 * for an established workspace. NN/G empty-state guidance:
 * "communicate system status; never let a primary nav surface
 * read as broken." The banner below tells the user what swap
 * happened so the fall-through is transparent rather than
 * surprising.
 *
 * Predicate construction is unified through `buildViewPredicate`
 * so the three places that need a predicate (the two fall-through
 * candidates + the actual render filter) all read from one
 * source. The two built-in predicates stay as separate computeds
 * because fallThroughActive needs both at the same time; the
 * render predicate reuses them when the active view matches.
 */
function buildViewPredicate(view: { filter: typeof MY_OPEN_VIEW.filter }) {
  return buildPredicate(view.filter, {
    currentUserUuid: authStore.user?.uuid ?? null,
  })
}

const myOpenPredicate = computed(() => buildViewPredicate(MY_OPEN_VIEW))
const allActivePredicate = computed(() => buildViewPredicate(ALL_ACTIVE_VIEW))

// My day falls through the same way: with nothing open assigned it
// shows All Active rather than an empty day.
const fallThroughActive = computed(() =>
  fallsThroughToAllActive(
    activeView.value.id,
    allCards.value,
    myOpenPredicate.value,
    allActivePredicate.value,
  ),
)

const afterViewFilter = computed<CardData[]>(() => {
  // Reuse the cached built-in predicates when the active view
  // matches one of them; build fresh for saved views and other
  // built-ins. Saves a buildPredicate() per render of the most
  // common case (MY_OPEN as default landing).
  const view = fallThroughActive.value ? ALL_ACTIVE_VIEW : activeView.value
  const predicate =
    view.id === MY_OPEN_VIEW.id ? myOpenPredicate.value
    : view.id === ALL_ACTIVE_VIEW.id ? allActivePredicate.value
    : buildViewPredicate(view)
  return allCards.value.filter(predicate)
})

const afterChipFilter = computed<CardData[]>(() =>
  afterViewFilter.value.filter(filters.predicate.value),
)

const sortedCards = applySort(afterChipFilter)
const buckets = grouping.buckets(sortedCards)

// ---------------------------------------------------------------
// Agenda (My day): one day of the filtered tickets, Booked then Any
// time, with Overdue above and No date below on today. The day lives
// here so the preview's arrow keys follow the jobs on screen. A day left
// on today moves on at midnight with it.
// ---------------------------------------------------------------
const today = useToday()
const agendaActive = computed<boolean>(
  () => activeView.value.shape.type === 'agenda' && !fallThroughActive.value,
)
const agendaDay = ref<Day>(today.value)
watch(today, (next, prev) => {
  if (agendaDay.value === prev) agendaDay.value = next
})
/** My day beside its map: the person's choice, kept on this device. */
const AGENDA_MAP_KEY = 'nosdesk.my-day.map'
function readAgendaMap(): boolean {
  try {
    return localStorage.getItem(AGENDA_MAP_KEY) === '1'
  } catch {
    return false
  }
}
const agendaMap = ref(readAgendaMap())
watch(agendaMap, (on) => {
  try {
    if (on) localStorage.setItem(AGENDA_MAP_KEY, '1')
    else localStorage.removeItem(AGENDA_MAP_KEY)
  } catch {
    // Storage is full or refused: the choice lasts for this visit.
  }
})
/** The map is on screen (asked for, the workspace draws maps, and a job of
 *  the day has a pin): the day takes the width a map needs. */
const agendaMapShown = ref(false)
const agendaPlan = computed(() => agendaFor(afterChipFilter.value, agendaDay.value, today.value))

/** The agenda's jobs on screen, in their order. */
const agendaCards = computed<CardData[]>(() => [
  ...agendaPlan.value.overdue,
  ...agendaPlan.value.booked,
  ...agendaPlan.value.anyTime,
  ...agendaPlan.value.undated,
])

const { segments } = useTicketsSummary(afterViewFilter)

const selection = useTicketSelection(sortedCards)

// ---------------------------------------------------------------
// Bulk selection (multi-row checkbox model). Coexists with the
// single-row split-view selection above — `selection` drives the
// preview pane, `bulkSelection` drives the floating action bar.
//
// `cacheKey` is a stable string fingerprint of "what does the
// current view show". When it changes (user switches saved view,
// applies a new filter chip, changes sort), useBulkSelection
// clears its picks because the previous selection no longer
// matches the new query — keeping stale ids around would let a
// bulk action target rows the user can no longer see.
// ---------------------------------------------------------------
const bulkCacheKey = computed<string>(() =>
  JSON.stringify({
    view: activeView.value.id,
    sortField: sortField.value,
    sortDir: sortDir.value,
    title: filters.title.value,
    statuses: Array.from(filters.status.value),
    priorities: Array.from(filters.priority.value),
    assignees: Array.from(filters.assignee.value),
    requesters: Array.from(filters.requester.value),
    sla: Array.from(filters.sla.value),
    cycles: Array.from(filters.cycle.value),
  }),
)
// The rows on screen: a collapsed group's rows are hidden, so select-all
// and shift-ranges reach only the rest, and a row whose group collapses
// leaves the selection, as a bulk action must not touch what you can't see.
const visibleCards = computed<CardData[]>(() =>
  buckets.value.length === 0
    ? sortedCards.value
    : buckets.value.filter((b) => !grouping.isCollapsed(b.key)).flatMap((b) => b.cards),
)
const bulkSelection = useBulkSelection<CardData>({
  items: visibleCards,
  cacheKey: bulkCacheKey,
  totalCount: computed(() => visibleCards.value.length),
})
watch(visibleCards, (cards) => {
  const shown = new Set(cards.map((c) => String(c.id)))
  for (const id of bulkSelection.selectedIds.value) {
    if (!shown.has(id)) bulkSelection.toggle(id)
  }
})
// The ticket last ticked on is where a bulk merge goes by default.
const bulkMergeDestinationId = computed<number | null>(() => {
  const id = bulkSelection.lastTickedId.value
  return id == null ? null : Number(id)
})
// Every matching card is on the client, so "select all" is the
// visible set.
function selectAllCards() {
  if (!bulkSelection.areAllOnPageSelected.value) bulkSelection.toggleAllOnPage()
}

// Esc clears the selection. Doesn't conflict with split-view's
// keyboard shortcuts because they're scoped to ArrowUp/Down/Enter.
// An Escape inside an open overlay (a bulk bar picker, a dialog)
// belongs to that overlay.
function onKeydownClearBulk(e: KeyboardEvent): void {
  if (e.key !== 'Escape') return
  if (bulkSelection.selectedCount.value === 0) return
  const target = e.target as HTMLElement | null
  if (
    target &&
    (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)
  ) {
    return
  }
  if (target?.closest('[data-dismissable-layer], [role="dialog"]')) return
  bulkSelection.clear()
}
if (typeof window !== 'undefined') {
  window.addEventListener('keydown', onKeydownClearBulk)
  onScopeDispose(() => window.removeEventListener('keydown', onKeydownClearBulk))
}

// Bulk action dispatchers. Each delegates to the sync store's
// bulk variant; the store handles per-ticket optimistic updates
// + rollback. We close the bulk selection on success so the
// user gets the visual confirmation of "your action landed".
async function handleBulkSetStatus(stateId: number, ticketIds: number[]): Promise<void> {
  const target = workflowStatesStore.findById(stateId)
  if (!target) return
  await ticketsStore.bulkMoveToWorkflowState(ticketIds, target)
  bulkSelection.clear()
}
async function handleBulkSetPriority(priority: string, ticketIds: number[]): Promise<void> {
  await ticketsStore.bulkPatchKanbanFields(ticketIds, {
    priority: priority as CardData['priority'],
  })
  bulkSelection.clear()
}
async function handleBulkSetAssignee(uuid: string, ticketIds: number[]): Promise<void> {
  await ticketsStore.bulkPatchKanbanFields(ticketIds, { assignee_uuid: uuid })
  bulkSelection.clear()
}

// Viewport-aware split-view gate. Per the useSplitView doc
// comment, the composable doesn't enforce viewport-aware
// clamping — the consumer falls back to single-pane below the
// `md` breakpoint (768px) so phones don't try to render a
// 360px-min preview pane next to the table. The user-toggled
// `splitView.enabled` value persists; we just hide the layout
// when there isn't room for it.
const isWideViewport = ref<boolean>(true)
{
  const mql = typeof window !== 'undefined' ? window.matchMedia('(min-width: 768px)') : null
  if (mql) {
    isWideViewport.value = mql.matches
    const onChange = (e: MediaQueryListEvent) => {
      isWideViewport.value = e.matches
    }
    mql.addEventListener('change', onChange)
    onScopeDispose(() => mql.removeEventListener('change', onChange))
  }
}
const splitViewActive = computed(() => splitView.enabled.value && isWideViewport.value)

/**
 * The agenda's preview: its own pick, apart from the list's split view
 * and selection. Picking a job opens the preview beside the day, and
 * closing it (the pane, the header toggle, Escape) clears the pick and
 * touches no list setting. The picked job stays in the preview while it
 * is edited off the shown day or out of the view; it is looked up in the
 * whole pool, not in the day.
 */
const agendaPickId = ref<number | null>(null)
const agendaPickCard = computed<CardData | null>(() =>
  agendaPickId.value == null ? null : (allCards.value.find((c) => c.id === agendaPickId.value) ?? null),
)
const agendaPreviewShowing = computed(
  () => agendaActive.value && isWideViewport.value && agendaPickCard.value != null,
)
const previewShowing = computed(() =>
  agendaActive.value ? agendaPreviewShowing.value : splitViewActive.value,
)

function openFromAgenda(id: number): void {
  if (isWideViewport.value) agendaPickId.value = id
  else open(id)
}

function closeAgendaPreview(): void {
  agendaPickId.value = null
}

/** Arrow keys on the agenda: the next or previous job on screen, or the
 *  first one when the pick has left the day. */
function moveAgendaPick(by: 1 | -1): void {
  const cards = agendaCards.value
  if (cards.length === 0) return
  const index = cards.findIndex((c) => c.id === agendaPickId.value)
  const next = index < 0 ? 0 : Math.max(0, Math.min(cards.length - 1, index + by))
  agendaPickId.value = cards[next].id
}

function toggleSplitView(): void {
  if (agendaActive.value) {
    agendaPickId.value = agendaPreviewShowing.value ? null : (agendaCards.value[0]?.id ?? null)
    return
  }
  splitView.toggle()
}

/** A plan write from a row: a drop's rank, a size, a time. */
function patchPlan(id: number, patch: Partial<CardData>): void {
  void ticketsStore.patchPlan(id, patch)
}

// Auto-select the first row whenever split-view turns on so the
// preview pane has something to render. Two distinct triggers
// share one effect:
//
//   1. splitViewActive flips on → try to select the first row.
//      No-op if sortedCards is still empty (initial mount, sync
//      subscription not yet resolved); the cards-arrive trigger
//      below picks it up when the data lands.
//   2. sortedCards changes → reconcile (drop selection if the
//      selected row vanished from the filter/sort) and, if
//      split-view is on, ensure first row is selected. Catches
//      the initial-mount race where splitViewActive fired with
//      empty cards and selectFirstIfNone was a no-op.
//
// selectFirstIfNone is idempotent (only acts when no selection),
// so calling it from both triggers is safe.
watch(
  splitViewActive,
  (on) => {
    // The agenda keeps its own pick; the list's waits until it shows.
    if (on && !agendaActive.value) selection.selectFirstIfNone()
    else if (!on) selection.clearSelected()
  },
  { immediate: true },
)
watch(sortedCards, () => {
  selection.reconcile()
  if (splitViewActive.value && !agendaActive.value) selection.selectFirstIfNone()
})

// Cache-first: the ticket pool is rehydrated from IndexedDB before this view
// mounts, so a warm start already has rows while this mount re-runs the network
// bootstrap. Gating on the load alone therefore shows a loading state over
// data we already have. Gate on "no rows yet" as well, so a warm launch paints
// immediately and the bootstrap reconciles behind it; a genuine cold load
// (empty pool) shows it until the pool reflects the server, which a subscribe
// that returned at once (a group another view is loading, a deferred fetch)
// does not mean. A load that failed says so instead (see listNotice).
const isInitiallyLoading = computed(
  () => !populated.value && !loadFailed.value && allCards.value.length === 0,
)

/** What the list says in place of its rows when it can't show them,
 *  ahead of any empty-state copy. */
const listNotice = computed<{
  title: string
  description?: string
  actionLabel?: string
  action?: () => void
} | null>(() => {
  // A pool that never loaded says so, not "All caught up". Nor does one
  // whose snapshot stopped partway with nothing of it in this view: an empty
  // view of partial rows isn't an empty queue.
  if (loadFailed.value && (allCards.value.length === 0 || sortedCards.value.length === 0)) {
    return {
      title: t('ticket-list-load-failed-title'),
      description: t('ticket-list-load-failed-description'),
      actionLabel: t('ticket-list-retry'),
      action: retryLoad,
    }
  }
  const r = resolution.value
  if (r.status === 'loading') return { title: t('ticket-list-view-loading') }
  if (r.status === 'failed') {
    return {
      title: t('ticket-list-view-load-failed-title'),
      description: t('ticket-list-load-failed-description'),
      actionLabel: t('ticket-list-retry'),
      action: r.retry,
    }
  }
  if (r.status === 'not-found') {
    return {
      title: t('ticket-list-view-not-found-title'),
      description: t('ticket-list-view-not-found-description'),
    }
  }
  if (r.status === 'unsupported') {
    return {
      title: t('ticket-list-view-unsupported-title'),
      description: t('ticket-list-view-unsupported-description'),
    }
  }
  return null
})

function open(cardId: number): void {
  router.push(ticketPathForId(cardId))
}

// Right-click context menu on list rows (table + mobile cards).
const { copy } = useClipboard()
const toast = useToastStore()
const pageActions = usePageActionsStore()
const flagMutation = useFlagTicketMutation()
const contextMenuTicketId = ref<number | null>(null)
const contextMenuPos = ref({ x: 0, y: 0 })
const showContextMenu = ref(false)
const showContextAssignModal = ref(false)
const contextAssignTicketIds = ref<number[]>([])
const showContextMergeDialog = ref(false)

const contextMenuBulkSelected = computed<boolean>(() => {
  const id = contextMenuTicketId.value
  if (id == null) return false
  return bulkSelection.isSelected(String(id))
})

const contextMenuAssigneeUuid = computed<string | null>(() => {
  const id = contextMenuTicketId.value
  if (id == null) return null
  return sortedCards.value.find((c) => c.id === id)?.assignee_uuid ?? null
})

const mergeSelectedTickets = computed<MergeDialogTicket[]>(() =>
  bulkSelection.selectedIds.value
    .map((s) => Number(s))
    .filter((n) => Number.isFinite(n))
    .map((id) => ticketsStore.byId(id).value)
    .filter((t): t is NonNullable<typeof t> => !!t)
    .map((t) => ({
      id: t.id,
      number: t.number,
      title: t.title,
      workflow_state_id: t.workflow_state_id,
    })),
)

/** Merge candidates shown in the menu and passed to the dialog.
 *  When exactly one row is bulk-selected and the user right-clicks
 *  a different ticket, include that ticket so merge is one click
 *  away without a second Select. */
const mergeCandidateTickets = computed<MergeDialogTicket[]>(() => {
  const selected = mergeSelectedTickets.value
  const id = contextMenuTicketId.value
  if (id == null || selected.length !== 1 || selected[0]?.id === id) {
    return selected
  }
  const ticket = ticketsStore.byId(id).value
  if (!ticket) return selected
  return [
    ...selected,
    {
      id: ticket.id,
      number: ticket.number,
      title: ticket.title,
      workflow_state_id: ticket.workflow_state_id,
    },
  ]
})

/** Where a merge from the context menu goes: the right-clicked ticket when
 *  it is one of the candidates, else the oldest, as the dialog picks. */
const contextMergeDestination = computed(() =>
  mergeDestination(mergeCandidateTickets.value, contextMenuTicketId.value),
)

const ticketContextMenuItems = computed<MenuItem[]>(() => {
  const items: MenuItem[] = [
    {
      id: 'open',
      label: t('views-ticket-preview-open'),
      icon: 'chevronRight',
    },
    {
      id: 'open-new-tab',
      label: t('recent-tickets-context-open-new-tab'),
      icon: 'openExternal',
    },
    {
      id: 'copy-link',
      label: t('recent-tickets-context-copy-link'),
      icon: 'link',
    },
    {
      id: 'copy-number',
      label: t('ticket-list-context-copy-number'),
      icon: 'copy',
    },
  ]

  items.push({
    id: 'actions-heading',
    label: t('ticket-list-context-actions-heading'),
    heading: true,
    divider: true,
  })

  // Offered only to someone who can be assigned tickets, as the assignee
  // picker's "You" row is.
  const me = authStore.isTechnician ? authStore.user?.uuid : undefined
  if (me && contextMenuAssigneeUuid.value !== me) {
    items.push({
      id: 'assign-to-me',
      label: t('ticket-list-context-assign-to-me'),
      icon: 'user',
    })
  }

  items.push({
    id: 'assign',
    label: t('ticket-list-bulk-assign'),
    icon: 'userPlus',
  })

  items.push({
    id: 'flag-for-docs',
    label: t('tickets-menu-flag-for-docs'),
    icon: 'flag',
  })

  items.push({
    id: 'selection-heading',
    label: t('ticket-list-context-selection-heading'),
    heading: true,
    divider: true,
  })

  items.push({
    id: 'toggle-select',
    label: contextMenuBulkSelected.value
      ? t('ticket-list-context-deselect')
      : t('ticket-list-context-select'),
    checked: contextMenuBulkSelected.value,
  })

  const destination = contextMergeDestination.value
  if (mergeCandidateTickets.value.length >= 2 && destination) {
    items.push({
      id: 'merge',
      label: t('ticket-list-context-merge-into', { number: String(ticketNumber(destination)) }),
      icon: 'link',
    })
  }

  return items
})

/** The agenda's row menu carries the list's ticket actions under its
 *  planning ones; the day has no bulk selection, so those go. */
const AGENDA_SKIPPED_ACTIONS = new Set(['selection-heading', 'toggle-select', 'merge'])
const agendaContextMenuItems = computed<MenuItem[]>(() =>
  ticketContextMenuItems.value.filter((item) => !AGENDA_SKIPPED_ACTIONS.has(item.id)),
)

function onAgendaMenuOpen(ticketId: number): void {
  contextMenuTicketId.value = ticketId
}

function handleTicketContextMenu(ticketId: number, event: MouseEvent): void {
  contextMenuTicketId.value = ticketId
  contextMenuPos.value = { x: event.clientX, y: event.clientY }
  showContextMenu.value = true
  if (splitViewActive.value) selection.setSelected(ticketId)
}

async function handleTicketContextMenuSelect(actionId: string): Promise<void> {
  const ticketId = contextMenuTicketId.value
  if (ticketId == null) return

  // Workspace-scoped in path mode so the link opens the right tenant.
  const ticketUrl = shareableTicketUrl({ id: ticketId, number: pooledTicketNumber(ticketId) })

  switch (actionId) {
    case 'open':
      open(ticketId)
      break
    case 'open-new-tab':
      window.open(ticketUrl, '_blank')
      break
    case 'copy-link':
      await copy(ticketUrl)
      break
    case 'copy-number':
      await copy(String(pooledTicketNumber(ticketId) ?? ''))
      break
    case 'assign-to-me': {
      const me = authStore.user?.uuid
      if (me) await handleBulkSetAssignee(me, [ticketId])
      break
    }
    case 'assign':
      contextAssignTicketIds.value = [ticketId]
      showContextAssignModal.value = true
      break
    case 'flag-for-docs': {
      const result = await flagMutation.mutateAsync({ ticketId })
      if (result.kind === 'flagged') toast.success(t('ticket-list-context-flagged-toast'))
      else if (result.kind === 'documented')
        toast.info(t('ticket-flag-already-documented', { title: result.page.title }))
      else toast.error(t('ticket-flag-failed'))
      break
    }
    case 'toggle-select':
      bulkSelection.toggle(String(ticketId))
      break
    case 'merge':
      if (mergeCandidateTickets.value.length >= 2) {
        showContextMergeDialog.value = true
      } else {
        toast.info(t('ticket-list-context-merge-hint'))
      }
      break
  }
}

function onContextAssignSelect(user: { uuid: string }): void {
  showContextAssignModal.value = false
  if (contextAssignTicketIds.value.length === 0) return
  void handleBulkSetAssignee(user.uuid, contextAssignTicketIds.value)
}

function onContextMerged(): void {
  showContextMergeDialog.value = false
  bulkSelection.clear()
}

useCreateTicketAction()

// ---------------------------------------------------------------
// Filter mutation adapters. The header speaks in (facet, value)
// pairs; we route those into the typed Sets the composable
// owns, reassigning the ref so dependent computeds re-evaluate.
// ---------------------------------------------------------------
function toggleFilter(facet: FilterFacet, raw: string): void {
  if (facet === 'title') return // title uses set-text instead
  if (facet === 'status') {
    const next = new Set(filters.status.value)
    const id = Number(raw)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    filters.status.value = next
    return
  }
  if (facet === 'priority') {
    const next = new Set(filters.priority.value)
    const v = raw as Priority
    if (next.has(v)) next.delete(v)
    else next.add(v)
    filters.priority.value = next
    return
  }
  if (facet === 'assignee') {
    const next = new Set(filters.assignee.value)
    if (next.has(raw)) next.delete(raw)
    else next.add(raw)
    filters.assignee.value = next
    return
  }
  if (facet === 'requester') {
    const next = new Set(filters.requester.value)
    if (next.has(raw)) next.delete(raw)
    else next.add(raw)
    filters.requester.value = next
    return
  }
  if (facet === 'sla') {
    const next = new Set(filters.sla.value)
    const v = raw as SlaFilter
    if (next.has(v)) next.delete(v)
    else next.add(v)
    filters.sla.value = next
    return
  }
  if (facet === 'cycle') {
    const next = new Set(filters.cycle.value)
    const id = Number(raw)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    filters.cycle.value = next
    return
  }
}

function setFilterText(facet: FilterFacet, value: string): void {
  if (facet === 'title') filters.title.value = value
}

function clearFilter(facet: FilterFacet): void {
  filters.clearFacet(facet)
}

// ---------------------------------------------------------------
// `/` opens the AddFilterMenu pre-selected to the Title facet,
// keeping search inside the unified filter model. Skip when the
// user is already typing in an input — pressing slash inside a
// new ticket title shouldn't yank focus.
// ---------------------------------------------------------------
const headerRef = ref<InstanceType<typeof TicketsHeader> | null>(null)

// Pull-to-refresh (Tauri app) binds to the mobile card list's scroll
// container; on the desktop split view the ref is null and nothing
// attaches.
const cardListRef = ref<InstanceType<typeof TicketsCardList> | null>(null)

function onKey(e: KeyboardEvent): void {
  const t = e.target as HTMLElement | null
  const tag = t?.tagName
  const inField = tag === 'INPUT' || tag === 'TEXTAREA' || t?.isContentEditable

  if (e.key === '/' && !inField) {
    e.preventDefault()
    headerRef.value?.openAddFilter('title')
    return
  }

  // Split-view keyboard nav. Arrow keys + Enter operate on the
  // selection when the preview pane is open and the user isn't
  // typing into an input.
  // Use the viewport-aware splitViewActive — keyboard nav for
  // selected-row arrow keys only makes sense when the preview pane
  // is actually visible.
  // A key a row already handled (the agenda's Enter and Alt+Shift+Arrow)
  // is not also a selection move, and a key on a control (a button, a
  // link, a menu item) is that control's. An agenda row's title is its
  // open control and still takes the arrows.
  if (!previewShowing.value || inField || e.defaultPrevented) return
  const control = t?.closest('button, a, select, [role="button"], [role="menuitem"]')
  if (control && !control.hasAttribute('data-row-open')) return
  const agenda = agendaActive.value
  if (e.key === 'ArrowDown' || e.key === 'j') {
    e.preventDefault()
    if (agenda) moveAgendaPick(1)
    else selection.move(1)
    return
  }
  if (e.key === 'ArrowUp' || e.key === 'k') {
    e.preventDefault()
    if (agenda) moveAgendaPick(-1)
    else selection.move(-1)
    return
  }
  if (e.key === 'Enter') {
    const id = agenda ? agendaPickId.value : selection.selectedId.value
    if (id != null) {
      e.preventDefault()
      open(id)
    }
    return
  }
  if (e.key === 'Escape') {
    if (agenda) closeAgendaPreview()
    else selection.clearSelected()
    return
  }
}

onMounted(() => {
  document.addEventListener('keydown', onKey)
})
onUnmounted(() => {
  document.removeEventListener('keydown', onKey)
})

// ---------------------------------------------------------------
// Save-as-view + rename + archive flows. Kept here (not in the
// resolver composable) because they reach into router + modal
// state — keeping them in the route component makes the
// composable testable without DOM globals.
//
// Save-as-view drives the shared SaveViewModal: opening the
// modal pre-fills the input with a "<active view> (copy)"
// suggestion when the active view is itself a saved view, or
// the built-in view's name otherwise. The actual create
// runs inside `handleSaveAsView` (called by the modal's @save
// emit) and routes to the new view's URL on success.
// ---------------------------------------------------------------
const isSaving = ref(false)
const showSaveModal = ref(false)
const savedViewsRef = savedViewsStore.viewsForProject(null)

const defaultSaveName = computed<string>(() =>
  activeView.value.source === 'saved'
    ? t('saved-view-copy-suffix', { name: activeView.value.name })
    : activeView.value.name,
)

// A view the list can't show (loading, missing, unsupported) has nothing
// to save: its filter is a stand-in that matches no ticket.
// INTERIM(a ViewResolution that carries the view in 1.2, leaving no stand-in to guard)
function saveAsView(): void {
  if (activeView.value.unresolved) return
  showSaveModal.value = true
}

async function handleSaveAsView(name: string): Promise<boolean> {
  const userUuid = authStore.user?.uuid
  if (!userUuid || activeView.value.unresolved) return false
  isSaving.value = true
  try {
    const created = await savedViewsStore.create({
      scope: 'private',
      scope_id: userUuid,
      name: name.trim(),
      shape: activeView.value.shape,
      filter: savedFilterFor(activeView.value, filters.chips.value),
      // Explicit so the row's dataset is set by the client
      // rather than relying on the backend default. Makes the
      // intent obvious in the diff and matches how the asset /
      // user surfaces write the field.
      dataset: 'tickets',
    })
    if (!created) return false
    router.push(ticketListLink({ view: created.uuid, chips: filters.chips.value }))
    return true
  } finally {
    isSaving.value = false
  }
}

// ---------------------------------------------------------------
// Saved-view editor modal. Replaces the earlier window.prompt /
// window.confirm pair with a single focused surface where rename
// and delete live together. Open state is the editing view itself
// (null = closed) so the modal naturally re-renders if the user
// opens a different view's editor without closing first.
// ---------------------------------------------------------------
const editingView = ref<SavedView | null>(null)

function openEditor(uuid: string): void {
  const view = savedViewsRef.value.find((v) => v.uuid === uuid)
  editingView.value = view ?? null
}

async function handleRename(uuid: string, name: string): Promise<boolean> {
  const result = await savedViewsStore.update(uuid, { name })
  return result !== null
}

async function handleDelete(uuid: string): Promise<boolean> {
  const ok = await savedViewsStore.deleteView(uuid)
  if (ok && activeView.value.uuid === uuid) {
    router.push(ticketListLink({ view: MY_OPEN_VIEW.id }))
  }
  return ok
}

// ---------------------------------------------------------------
// Calendar overlays: dates that are not tickets, for the days the
// calendar shows, and its range, kept per view.
// ---------------------------------------------------------------
const calendarRange = useCalendarRange(activeView)
const overlayCache = ref<Map<string, CalendarOverlayEntry[]>>(new Map())
const calendarOverlays = ref<CalendarOverlay[]>([])

/** The label for an entry, worded here where the server sends a kind
 *  and the device; anything else keeps the server's text. */
function overlayLabel(e: CalendarOverlayEntry): string {
  if (e.kind === 'warranty_expiry') return t('calendar-warranty-ends', { device: e.device_name })
  return e.label
}

function entryToOverlay(e: CalendarOverlayEntry): CalendarOverlay {
  return {
    id: `${e.kind}:${e.device_id}:${e.date}`,
    date: e.date,
    kind: e.kind,
    label: overlayLabel(e),
    href: `/assets/${e.device_id}`,
  }
}

/** The window the calendar last asked for. A slower answer for an
 *  earlier window (a quick run of month turns, a switch to the agenda)
 *  arrives after it and is dropped. */
let overlayKey = ''

async function loadOverlays(start: string, end: string): Promise<void> {
  const key = `${start}..${end}`
  overlayKey = key
  const cached = overlayCache.value.get(key)
  if (cached) {
    calendarOverlays.value = cached.map(entryToOverlay)
    return
  }
  try {
    const rows = await calendarOverlaysService.list(start, end)
    overlayCache.value.set(key, rows)
    if (key === overlayKey) calendarOverlays.value = rows.map(entryToOverlay)
  } catch {
    if (key === overlayKey) calendarOverlays.value = []
  }
}

function onCalendarVisibleRange(range: { start: string; end: string }): void {
  void loadOverlays(range.start, range.end)
}

const slaOverlays = computed<CalendarOverlay[]>(() =>
  slaCalendarOverlays(afterViewFilter.value, {
    slaEnabled: capabilities.slaEnabled.value,
    now: slaNow(),
    timezone: planningTimezone(),
    label: (fell, card) =>
      t(fell ? 'calendar-sla-breached' : 'calendar-sla-target', { title: card.title }),
    href: (card) => ticketRoute(card.number),
  }),
)

const mergedCalendarOverlays = computed<CalendarOverlay[]>(() => [
  ...calendarOverlays.value,
  ...slaOverlays.value,
])

// ---------------------------------------------------------------
// Split-view resize. Uses the shared `useDragGesture`
// composable for the gesture mechanics (pointer capture, rAF
// coalescing, will-change, cleanup). Strategy is LIVE: the
// preview pane is one element, so writing the new pixel width
// each rAF tick is cheap. We skip `setPaneWidth` during the
// drag (it persists to localStorage on every call) and only
// commit through it on pointerup.
//
// `direction: -1` because the divider sits on the LEFT edge of
// a right-anchored pane: dragging left should grow the pane.
// ---------------------------------------------------------------
const paneDrag = useDragGesture()
function startPaneResize(event: PointerEvent): void {
  paneDrag.begin(event, {
    axis: 'x',
    direction: -1,
    startValue: splitView.paneWidth.value,
    clamp: (raw) =>
      Math.max(splitView.minPaneWidth, Math.min(splitView.maxPaneWidth, raw)),
    onUpdate: (value) => {
      // Direct ref mutation: skips the localStorage write that
      // setPaneWidth would do every frame.
      splitView.paneWidth.value = Math.round(value)
    },
    onCommit: (value) => {
      // setPaneWidth re-clamps + persists. Final source of truth.
      splitView.setPaneWidth(value)
    },
  })
}
</script>

<template>
  <div class="flex flex-col h-full bg-app">
    <PullToRefresh :target="cardListRef?.rootEl ?? null" />
    <TicketsHeader
      ref="headerRef"
      :tab-items="tabItems"
      :overflow-items="overflowItems"
      :all-view-items="allViewItems"
      :active-view-id="activeView.id"
      :source-cards="afterViewFilter"
      :density="density"
      :group-by="grouping.groupBy.value"
      :sort-field="sortField"
      :sort-dir="sortDir"
      :visible-columns="visibleColumnIds"
      :can-save-layout-to-view="canSaveLayoutToView"
      :layout-dirty="layoutDirty"
      :summary-segments="agendaActive ? [] : segments"
      :active-facets="filters.activeFacets.value"
      :filter-title="filters.title.value"
      :filter-status="filters.status.value"
      :filter-priority="filters.priority.value"
      :filter-assignee="filters.assignee.value"
      :filter-requester="filters.requester.value"
      :can-save-view="!activeView.unresolved"
      :filter-sla="filters.sla.value"
      :filter-cycle="filters.cycle.value"
      :split-view-enabled="agendaActive ? agendaPreviewShowing : splitView.enabled.value"
      :facet-order="facetOrder"
      :available-columns="availableColumns"
      @select-view="selectViewById"
      @edit-view="openEditor"
      @save-as-view="saveAsView"
      @set-density="setDensity"
      @set-group-by="grouping.setGroupBy"
      @set-sort="setSort"
      @toggle-column="toggleColumn"
      @reset-layout="resetColumns"
      @save-layout-to-view="saveLayoutToView"
      @toggle-filter="toggleFilter"
      @clear-filter="clearFilter"
      @set-filter-text="setFilterText"
      @toggle-split-view="toggleSplitView"
    />

    <!-- Fall-through banner: My Open was empty, we transparently
         swapped to All Active so the surface isn't blank. Inline,
         dismissable-by-navigation (clicking another view clears
         the swap). -->
    <div
      v-if="fallThroughActive"
      class="px-4 py-2 text-xs text-secondary bg-surface-alt border-b border-default flex items-center gap-2"
    >
      <span class="font-medium text-primary">{{ $t('ticket-list-empty-no-assigned-message') }}</span>
      <span>{{ $t('ticket-list-empty-showing-all-active') }}</span>
    </div>

    <!-- The snapshot stopped partway: the rows shown are some of them. -->
    <div
      v-if="loadFailed && !listNotice"
      class="px-4 py-2 text-xs text-secondary bg-surface-alt border-b border-default flex items-center gap-2"
      role="status"
      data-load-partial
    >
      <span class="font-medium text-primary">{{ $t('ticket-list-load-partial') }}</span>
      <Button variant="secondary" size="xs" class="ml-auto" @click="retryLoad">
        {{ $t('ticket-list-retry') }}
      </Button>
    </div>

    <TicketsListNotice
      v-if="listNotice"
      :title="listNotice.title"
      :description="listNotice.description"
      :action-label="listNotice.actionLabel"
      @action="listNotice.action?.()"
    />

    <div
      v-else-if="isInitiallyLoading"
      class="flex-1 flex items-center justify-center text-tertiary text-sm"
    >
      {{ $t('ticket-list-loading') }}
    </div>

    <CalendarView
      v-else-if="activeView.shape.type === 'calendar'"
      v-model:range="calendarRange"
      class="flex-1 min-h-0"
      :cards="afterChipFilter"
      :date-field="activeView.shape.date_field"
      :overlays="mergedCalendarOverlays"
      @open="open"
      @patch="patchPlan"
      @visible-range="onCalendarVisibleRange"
    />

    <!-- Contextual empty states. Affirmation copy ("clear" / "caught
         up") on per-view empties so the surface reads as success not
         broken; "no tickets match" stays as the fallback for
         user-applied filters that produce no rows. NN/G empty-state
         guidance §3: communicate system status, never let a primary
         nav surface look broken. -->
    <div
      v-else-if="sortedCards.length === 0"
      class="flex-1 flex flex-col items-center justify-center gap-1 px-6 text-center text-tertiary text-sm"
    >
      <!-- Never had a ticket: the pool holds every ticket in every state, so
           an empty pool that reflects the server is the first run, not a
           clear queue. A pool that never loaded falls through to the
           ordinary copy rather than claiming there is nothing. -->
      <FirstTicketsState
        v-if="populated && allTickets.length === 0"
        :is-admin="authStore.isAdmin"
        :creating="pageActions.creating"
        @create="pageActions.invokeCreate()"
      />
      <template v-else-if="filters.activeFacets.value.length > 0">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-no-match-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-no-match-description') }}</p>
      </template>
      <template v-else-if="activeView.id === 'triage'">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-triage-clear-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-triage-clear-description') }}</p>
      </template>
      <template v-else-if="activeView.id === MY_OPEN_VIEW.id || activeView.id === MY_DAY_VIEW.id">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-all-caught-up-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-all-caught-up-description') }}</p>
      </template>
      <template v-else-if="activeView.id === ALL_ACTIVE_VIEW.id">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-no-active-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-no-active-description') }}</p>
      </template>
      <template v-else-if="activeView.id === 'all-tickets'">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-all-tickets-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-all-tickets-description') }}</p>
      </template>
      <template v-else-if="activeView.id === 'unassigned'">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-unassigned-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-unassigned-description') }}</p>
      </template>
      <template v-else-if="activeView.id === 'overdue'">
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-overdue-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-overdue-description') }}</p>
      </template>
      <template v-else>
        <p class="font-medium text-primary">{{ $t('ticket-list-empty-no-in-view-title') }}</p>
        <p class="text-xs">{{ $t('ticket-list-empty-no-in-view-description') }}</p>
      </template>
    </div>

    <!-- My day: the agenda, with the preview beside it once a job is
         picked (from 768px; a phone opens the ticket). The day keeps to
         720px; past 1280px the preview takes the room beyond it. -->
    <div
      v-else-if="agendaActive"
      class="flex-1 flex min-h-0 min-w-0"
    >
      <AgendaView
        v-model:day="agendaDay"
        v-model:map="agendaMap"
        class="min-w-0"
        :class="agendaMapShown ? 'flex-1' : 'flex-[1_1_45rem] border-subtle xl:max-w-[45rem] xl:border-r'"
        @map-shown="agendaMapShown = $event"
        :plan="agendaPlan"
        :today="today"
        :selected-id="agendaPreviewShowing ? agendaPickId : null"
        :extra-menu-items="agendaContextMenuItems"
        @open="openFromAgenda"
        @patch="patchPlan"
        @menu-open="onAgendaMenuOpen"
        @menu-action="handleTicketContextMenuSelect"
      />
      <div
        v-if="agendaPreviewShowing"
        class="flex max-w-[30rem] shrink-0 grow-0 basis-[22.5rem] border-l border-subtle xl:-ml-px xl:grow"
      >
        <TicketPreviewPane
          class="w-full"
          :card="agendaPickCard"
          @open="open"
          @close="closeAgendaPreview"
        />
      </div>
    </div>

    <!-- Mobile: card list. Stacks each ticket's attributes
         vertically so a phone shows ~5-6 facts per row without
         horizontal scroll. Same `sortedCards` source so sort /
         filter state matches the desktop table exactly. -->
    <TicketsCardList
      v-else-if="!isWideViewport"
      ref="cardListRef"
      :cards="sortedCards"
      :buckets="buckets"
      :is-collapsed="grouping.isCollapsed"
      :manual="sortField === MANUAL_SORT"
      class="flex-1 min-h-0"
      @open="open"
      @contextmenu="handleTicketContextMenu"
      @toggle-bucket="grouping.toggleCollapsed"
      @patch="patchPlan"
    />

    <!-- Desktop: split-view layout. Table on the left, divider,
         preview on the right. The table becomes the flex-1
         element so it gobbles available space; the preview is a
         fixed-width column the user can resize. When split-view
         is off the table renders standalone (single-pane). -->
    <div
      v-else
      class="flex-1 flex min-h-0 min-w-0"
    >
      <TicketsTable
        :cards="sortedCards"
        :visible-columns="visibleColumns"
        :row-class="rowClass"
        :cell-padding="cellPadding"
        :sort-field="sortField"
        :sort-dir="sortDir"
        :layout="layout"
        :col-style="colStyle"
        :buckets="buckets"
        :is-collapsed="grouping.isCollapsed"
        :selected-id="splitViewActive ? selection.selectedId.value : undefined"
        :bulk-selection="bulkSelection"
        :manual="sortField === MANUAL_SORT"
        class="flex-1 min-w-0"
        @open="open"
        @select="selection.setSelected"
        @contextmenu="handleTicketContextMenu"
        @toggle-sort="toggleSort"
        @toggle-bucket="grouping.toggleCollapsed"
        @patch="patchPlan"
      />

      <!-- Split-view divider + preview pane. Mounted only while
           split-view is enabled so the layout collapses cleanly
           when the user toggles off. The Transition wraps both
           the divider and the pane so they enter / leave as a
           single unit (a slide-in from the right edge with a
           subtle fade). -->
      <Transition name="split-pane">
        <div
          v-if="splitViewActive"
          class="flex shrink-0"
        >
          <div
            class="w-1 cursor-col-resize bg-subtle hover:bg-accent/40 active:bg-accent/60 transition-colors shrink-0 touch-none"
            :title="`Drag to resize preview (${splitView.paneWidth.value}px)`"
            @pointerdown="startPaneResize"
          />
          <div
            class="shrink-0"
            :style="{ width: `${splitView.paneWidth.value}px` }"
          >
            <TicketPreviewPane
              :card="selection.selectedCard.value"
              @open="open"
              @close="selection.clearSelected"
            />
          </div>
        </div>
      </Transition>
    </div>

    <SavedViewEditorModal
      :view="editingView"
      @close="editingView = null"
      @rename="handleRename"
      @delete="handleDelete"
    />

    <SaveViewModal
      :show="showSaveModal"
      :default-name="defaultSaveName"
      @save="handleSaveAsView"
      @close="showSaveModal = false"
    />

    <!-- Floating bulk-action bar. Renders only when at least one
         row is checked (the component handles its own visibility
         via the selection count). Sits at the bottom-center of
         the viewport over the table — fixed positioning so it
         floats above the split-pane preview when active. -->
    <TicketsBulkBar
      :selected-ids="bulkSelection.selectedIds.value"
      :total-count="visibleCards.length"
      :preferred-destination-id="bulkMergeDestinationId"
      @select-all="selectAllCards"
      @clear="bulkSelection.clear"
      @set-status="handleBulkSetStatus"
      @set-priority="handleBulkSetPriority"
      @set-assignee="handleBulkSetAssignee"
    />

    <ContextMenu
      :open="showContextMenu"
      :items="ticketContextMenuItems"
      :x="contextMenuPos.x"
      :y="contextMenuPos.y"
      @select="handleTicketContextMenuSelect"
      @close="showContextMenu = false"
    />

    <UserSelectionModal
      :show="showContextAssignModal"
      scope="assignee"
      @close="showContextAssignModal = false"
      @select-user="onContextAssignSelect"
    />

    <MergeTicketsDialog
      :open="showContextMergeDialog"
      :selected-tickets="mergeCandidateTickets"
      :preferred-destination-id="contextMenuTicketId"
      @close="showContextMergeDialog = false"
      @merged="onContextMerged"
    />
  </div>
</template>

<style scoped>
/* Split-view enter / leave. The pane slides in from the right
   edge with a brief fade; on exit it reverses with a snappier
   ease-in curve (the "appear graceful, dismiss snappy" rhythm
   that makes a panel feel like an intentional surface rather
   than a window flicker). The table snaps to its new width
   beside the pane — animating both flex children would require
   measured-width JS animation which isn't worth the complexity. */
.split-pane-enter-active {
  transition:
    transform 220ms cubic-bezier(0.16, 1, 0.3, 1),
    opacity 160ms ease-out;
}
.split-pane-leave-active {
  transition:
    transform 160ms cubic-bezier(0.4, 0, 1, 1),
    opacity 120ms ease-in;
}
.split-pane-enter-from,
.split-pane-leave-to {
  opacity: 0;
  transform: translateX(24px);
}

@media (prefers-reduced-motion: reduce) {
  .split-pane-enter-active,
  .split-pane-leave-active {
    transition: opacity 100ms linear;
  }
  .split-pane-enter-from,
  .split-pane-leave-to {
    transform: none;
  }
}
</style>
