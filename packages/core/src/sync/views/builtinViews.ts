/**
 * Built-in saved views shipped with the platform.
 *
 * Phase 5 hard-codes Triage and My Queue here so the views are
 * available without a saved-views CRUD surface (which lands in a
 * follow-up). The shape mirrors what a SavedView row would carry
 * — that's deliberate so the migration to DB-backed saved views
 * can replace `BUILTIN_VIEWS` with a fetch + cache without
 * touching consumers.
 */
import type { AgendaViewShape, CalendarViewShape, FilterState, ListViewShape } from './types'
import { HIDDEN_FROM_LISTS_CATEGORIES, TERMINAL_CATEGORIES } from '../../types/workflow'

export interface BuiltInView {
  /** Stable id used in the URL (`?view=my-open`). */
  id:
    | 'my-open'
    | 'my-day'
    | 'all-active'
    | 'all-tickets'
    | 'unassigned'
    | 'overdue'
    | 'triage'
    | 'awaiting-approval'
    | 'calendar'
    | 'dashboard-created'
    | 'dashboard-resolved'
    | 'dashboard-open'
  /** English fallback labels, kept for pre-i18n call sites and as
   * the `fallback` argument to `translate()` so the UI never blanks
   * if the Fluent bundle hasn't initialised yet. */
  name: string
  description: string
  /** Fluent keys resolved at render time so locale switches reflect
   * without re-creating the constants module. */
  nameKey: string
  descriptionKey: string
  /** Built-ins ship list, agenda and calendar shapes. The TicketsList
   * view branches on `shape.type` to pick the renderer. */
  shape: ListViewShape | AgendaViewShape | CalendarViewShape
  filter: FilterState
}

const baseListShape: Omit<ListViewShape, 'columns'> = {
  type: 'list',
  group_by: { primary: 'workflow_state.category' },
  sort: [{ field: 'last_activity_at', dir: 'desc' }],
  // Ticket id leads — it's the row's reference handle (people
  // say "looking at #1234" in chat / email / commits) and a
  // short, scannable anchor that aligns flush left for quick
  // scanning. Title sits second as the primary content. Bug
  // history: leaving `id` out of this list meant `Reset
  // columns` returned to a no-id layout, and re-toggling id
  // through the picker appended it to the rightmost slot —
  // contradicting the registry's `defaultVisible: true` for id.
  visible_card_fields: [
    'id',
    'title',
    'workflow_state',
    'priority',
    'assignee_uuid',
    'last_activity_at',
  ],
  card_density: 'comfortable',
  swimlane_collapse_state: {},
  filter_id: null,
  row_height: 'compact',
}

const defaultColumns: ListViewShape['columns'] = [
  { field: 'id', width: 80, pinned: 'left' },
  { field: 'title', sortable: true },
  { field: 'workflow_state', width: 140, sortable: true },
  { field: 'priority', width: 100, sortable: true },
  { field: 'assignee_uuid', width: 160 },
  { field: 'last_activity_at', width: 160, sortable: true },
]

/** Categories the active views leave out: done, cancelled and merged. A
 * merge source is finished with; its work goes on in the ticket it was
 * merged into. */
const CLOSED_CATEGORIES: string[] = [...TERMINAL_CATEGORIES]

const baseFilter: Omit<FilterState, 'predicate' | 'quick_filters'> = {
  scope: {
    project_ids: 'all',
    cycle_ids: 'all',
    group_ids: 'all',
    include_archived: false,
  },
}

/** Every ticket in a regular list: all but merged ones. */
const LISTED_FILTER: FilterState = {
  ...baseFilter,
  predicate: {
    combinator: 'AND',
    children: [
      { field: 'workflow_state.category', op: 'not_in', value: [...HIDDEN_FROM_LISTS_CATEGORIES] },
    ],
  },
  quick_filters: [],
}

/** Every ticket, merged ones too: a drill-down whose KPI counts them. */
const EVERY_TICKET_FILTER: FilterState = {
  ...baseFilter,
  predicate: { combinator: 'AND', children: [] },
  quick_filters: [],
}

/** Default landing view for an active agent: tickets assigned to the
 * current user that aren't done, cancelled or merged. When none are,
 * TicketsListView shows ALL_ACTIVE_VIEW in its place
 * (`fallsThroughToAllActive`), so an agent with no open assignments
 * never lands on a blank screen or on a list of finished work.
 *
 * Naming: peer helpdesks (Zendesk "Your unsolved", Help Scout
 * "Mine", Front "Assigned to me") all use "Mine"-style language.
 * "My Open" is the most explicit, and its predicate keeps it true. */
export const MY_OPEN_VIEW: BuiltInView = {
  id: 'my-open',
  name: 'My Open',
  description: 'Open tickets assigned to you',
  nameKey: 'builtin-view-my-open-name',
  descriptionKey: 'builtin-view-my-open-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: {
    ...baseFilter,
    predicate: {
      combinator: 'AND',
      children: [
        { field: 'workflow_state.category', op: 'not_in', value: CLOSED_CATEGORIES },
      ],
    },
    // `mine` quick filter pulls the current user's UUID from the
    // evaluator context, so this view round-trips through URL
    // serialization without baking a specific UUID in.
    quick_filters: ['mine'],
  },
}

/** The day's work: your open tickets planned for one day, as an agenda
 * (`planOrder.ts`): Booked jobs by time, then Any time jobs in the order
 * you placed them, the rest by priority. A ticket's plan day is its start
 * date, else its due date. The shape keeps a list's columns (Due in
 * Updated's place) for when the view falls through to All Active. Listed
 * second, after My Open, which stays the landing view. It took My
 * Active's place: same tickets, so `?view=my-active` opens it. */
export const MY_DAY_VIEW: BuiltInView = {
  id: 'my-day',
  name: 'My day',
  description: 'Your open tickets planned for the day',
  nameKey: 'builtin-view-my-day-name',
  descriptionKey: 'builtin-view-my-day-description',
  shape: {
    ...baseListShape,
    type: 'agenda',
    group_by: { primary: 'due_date' },
    sort: [{ field: 'due_date', dir: 'asc' }],
    visible_card_fields: baseListShape.visible_card_fields.map((f) =>
      f === 'last_activity_at' ? 'due_date' : f,
    ),
    columns: defaultColumns.map((c) =>
      c.field === 'last_activity_at' ? { field: 'due_date', width: 96, sortable: true } : c,
    ),
  },
  filter: {
    ...baseFilter,
    predicate: {
      combinator: 'AND',
      children: [
        { field: 'workflow_state.category', op: 'not_in', value: CLOSED_CATEGORIES },
      ],
    },
    quick_filters: ['mine'],
  },
}

/** Workspace-wide active queue: every ticket that isn't done or
 * cancelled. Industry equivalent: GitHub Issues' default
 * `is:open` filter, JSM's "All open queue", HubSpot's pipeline
 * board. Used as the smart-fall-through target when MY_OPEN is
 * empty so the default landing surface is never blank for an
 * established workspace. */
export const ALL_ACTIVE_VIEW: BuiltInView = {
  id: 'all-active',
  name: 'All Active',
  description: 'Every ticket that hasn\'t been resolved or cancelled',
  nameKey: 'builtin-view-all-active-name',
  descriptionKey: 'builtin-view-all-active-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: {
    ...baseFilter,
    predicate: {
      combinator: 'AND',
      children: [
        { field: 'workflow_state.category', op: 'not_in', value: CLOSED_CATEGORIES },
      ],
    },
    quick_filters: [],
  },
}

/** The firehose: every ticket in scope regardless of status, done
 * and cancelled included. The place you go to search history, audit
 * an old resolution, or confirm nothing fell through the cracks.
 * Merged tickets stay out, as they do of every regular list. */
export const ALL_TICKETS_VIEW: BuiltInView = {
  id: 'all-tickets',
  name: 'All Tickets',
  description: 'Every ticket but merged ones, resolved and cancelled included',
  nameKey: 'builtin-view-all-tickets-name',
  descriptionKey: 'builtin-view-all-tickets-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: LISTED_FILTER,
}

/** Dispatch queue: active tickets that nobody owns yet. The
 * primary surface for a team lead or rotating dispatcher who
 * decides who picks up what. Pairs the `unassigned` quick filter
 * (assignee is null) with the active-status predicate so closed
 * tickets that were never assigned don't clutter the queue. */
export const UNASSIGNED_VIEW: BuiltInView = {
  id: 'unassigned',
  name: 'Unassigned',
  description: 'Active tickets with no assignee',
  nameKey: 'builtin-view-unassigned-name',
  descriptionKey: 'builtin-view-unassigned-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: {
    ...baseFilter,
    predicate: {
      combinator: 'AND',
      children: [
        { field: 'workflow_state.category', op: 'not_in', value: CLOSED_CATEGORIES },
      ],
    },
    quick_filters: ['unassigned'],
  },
}

/** Past-due watchlist: active tickets whose due_date has elapsed.
 * The `overdue` quick filter compares due_date against now; the
 * active-status predicate keeps resolved-but-late tickets out so
 * the list is actionable (things that are both late AND still
 * open) rather than a historical record of every missed date. */
export const OVERDUE_VIEW: BuiltInView = {
  id: 'overdue',
  name: 'Overdue',
  description: 'Active tickets past their due date',
  nameKey: 'builtin-view-overdue-name',
  descriptionKey: 'builtin-view-overdue-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: {
    ...baseFilter,
    predicate: {
      combinator: 'AND',
      children: [
        { field: 'workflow_state.category', op: 'not_in', value: CLOSED_CATEGORIES },
      ],
    },
    quick_filters: ['overdue'],
  },
}

export const TRIAGE_VIEW: BuiltInView = {
  id: 'triage',
  name: 'Triage',
  description: 'Tickets awaiting initial categorisation',
  nameKey: 'builtin-view-triage-name',
  descriptionKey: 'builtin-view-triage-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: {
    ...baseFilter,
    // Architecture spec calls for `triage_state = 'untriaged' AND cycle = null`
    // but neither field is in the current schema. Stand-in: filter
    // on workflow_state.category. Semantically equivalent today
    // and the predicate switches over to the spec'd fields when
    // they ship in Phase 6.
    predicate: {
      combinator: 'AND',
      children: [
        { field: 'workflow_state.category', op: 'eq', value: 'triage' },
      ],
    },
    quick_filters: [],
  },
}

/** Requests waiting for approval. Listed only when some request type needs
 * approval; in a workspace that holds waiting requests back, this is the one
 * place they show. */
export const AWAITING_APPROVAL_VIEW: BuiltInView = {
  id: 'awaiting-approval',
  name: 'Awaiting approval',
  description: 'Requests waiting for an approver',
  nameKey: 'builtin-view-awaiting-approval-name',
  descriptionKey: 'builtin-view-awaiting-approval-description',
  shape: { ...baseListShape, columns: defaultColumns },
  filter: {
    ...baseFilter,
    predicate: {
      combinator: 'AND',
      children: [{ field: 'approval_state', op: 'eq', value: 'pending' }],
    },
    quick_filters: [],
  },
}

/** @deprecated use MY_OPEN_VIEW. Kept as a transitional alias so
 * any in-flight URL with `?view=my-queue` still resolves; remove
 * once telemetry shows zero hits over a 30-day window. */
export const MY_QUEUE_VIEW = MY_OPEN_VIEW

/** Calendar view of every ticket with a due_date. Anchors on
 * `due_date` because that's what calendars are for; created_at /
 * last_activity_at are reserved as alternate anchors when the
 * shape gets a saved-view editor. */
const baseCalendarShape: CalendarViewShape = {
  type: 'calendar',
  group_by: { primary: 'workflow_state.category' },
  sort: [{ field: 'due_date', dir: 'asc' }],
  visible_card_fields: ['title', 'priority', 'assignee_uuid', 'due_date'],
  card_density: 'compact',
  swimlane_collapse_state: {},
  filter_id: null,
  time_axis: { unit: 'month', start: '', end: '' },
  date_field: 'due_date',
}

export const CALENDAR_VIEW: BuiltInView = {
  id: 'calendar',
  name: 'Calendar',
  description: 'Tickets placed on the day they are planned for',
  nameKey: 'builtin-view-calendar-name',
  descriptionKey: 'builtin-view-calendar-description',
  shape: baseCalendarShape,
  filter: LISTED_FILTER,
}

/** Order matters: the first item is the visual default in the
 * sidebar / view-switcher, and the resolution chain falls back to
 * MY_OPEN_VIEW (also the first entry) when nothing else matches.
 * Re-ordering changes the perceived front door of the product. */
export const BUILTIN_VIEWS: BuiltInView[] = [
  MY_OPEN_VIEW,
  MY_DAY_VIEW,
  ALL_ACTIVE_VIEW,
  ALL_TICKETS_VIEW,
  UNASSIGNED_VIEW,
  OVERDUE_VIEW,
  TRIAGE_VIEW,
  AWAITING_APPROVAL_VIEW,
  CALENDAR_VIEW,
]

/** The Open KPI's list: tickets with no `closed_at`, as the KPI counts
 * them. The view carries it too, so the view never lists closed work. */
const DASHBOARD_OPEN_FILTER: FilterState = {
  ...baseFilter,
  predicate: {
    combinator: 'AND',
    children: [{ field: 'closed_at', op: 'is_empty', value: null }],
  },
  quick_filters: [],
}

/** Dashboard KPI drill-down views. Not listed in the view switcher;
 * reached via `/tickets?view=dashboard-*` from dashboard widgets. */
export const DASHBOARD_BUILTIN_VIEWS: BuiltInView[] = [
  {
    id: 'dashboard-created',
    name: 'Created',
    description: 'Tickets created in the dashboard time range',
    nameKey: 'builtin-view-dashboard-created-name',
    descriptionKey: 'builtin-view-dashboard-created-description',
    shape: { ...baseListShape, columns: defaultColumns },
    filter: { ...baseFilter, predicate: { combinator: 'AND', children: [] }, quick_filters: [] },
  },
  {
    id: 'dashboard-resolved',
    name: 'Resolved',
    description: 'Tickets resolved in the dashboard time range',
    nameKey: 'builtin-view-dashboard-resolved-name',
    descriptionKey: 'builtin-view-dashboard-resolved-description',
    shape: { ...baseListShape, columns: defaultColumns },
    filter: { ...baseFilter, predicate: { combinator: 'AND', children: [] }, quick_filters: [] },
  },
  {
    id: 'dashboard-open',
    name: 'Open',
    description: 'Tickets that are not yet closed',
    nameKey: 'builtin-view-dashboard-open-name',
    descriptionKey: 'builtin-view-dashboard-open-description',
    shape: { ...baseListShape, columns: defaultColumns },
    filter: DASHBOARD_OPEN_FILTER,
  },
]

export function isDashboardBuiltinViewId(id: string): boolean {
  return DASHBOARD_BUILTIN_VIEWS.some((v) => v.id === id)
}

/** Whether a view lists requests held for approval in a workspace that
 *  holds them back. The working queues don't; the approval queue does,
 *  as do All Tickets (every ticket) and the dashboard drill-downs, whose
 *  KPIs count held requests, so each list matches the number that led
 *  to it. */
export function showsHeldRequests(viewId: string): boolean {
  return (
    viewId === AWAITING_APPROVAL_VIEW.id
    || viewId === ALL_TICKETS_VIEW.id
    || isDashboardBuiltinViewId(viewId)
  )
}

/** Narrowing a drill-down can carry beyond its time window. The
 * Completed work heatmap counts Done tickets only, credited to one
 * person; the Resolved KPI counts every closed ticket but merged ones,
 * so these stay opt-in and the KPI's list keeps matching its count. */
export interface DashboardDrillDownScope {
  /** Done tickets only, leaving out cancelled ones as well as merged. */
  doneOnly?: boolean
  /** Tickets credited to this user: assigned to them, or closed by
   * them when unassigned. */
  creditedTo?: string
}

/** Apply dashboard time-window params from the URL to a drill-down
 * view filter so the list matches the KPI the user clicked. */
export function resolveDashboardViewFilter(
  viewId: string,
  from?: string,
  to?: string,
  scope: DashboardDrillDownScope = {},
): FilterState {
  switch (viewId) {
    case 'dashboard-created':
      if (from && to) {
        return {
          ...baseFilter,
          predicate: {
            combinator: 'AND',
            children: [
              { field: 'created_at', op: 'gte', value: from },
              { field: 'created_at', op: 'lt', value: to },
            ],
          },
          quick_filters: [],
        }
      }
      return EVERY_TICKET_FILTER
    case 'dashboard-resolved':
      if (from && to) {
        return {
          ...baseFilter,
          predicate: {
            combinator: 'AND',
            children: [
              { field: 'closed_at', op: 'is_not_empty', value: null },
              { field: 'closed_at', op: 'gte', value: from },
              { field: 'closed_at', op: 'lt', value: to },
              // A merged ticket closes without being resolved; the
              // Resolved count leaves it out, so the list does too.
              { field: 'workflow_state.category', op: 'not_in', value: ['merged'] },
              ...(scope.doneOnly
                ? [{ field: 'workflow_state.category', op: 'eq' as const, value: 'done' }]
                : []),
              ...(scope.creditedTo
                ? [{
                    combinator: 'OR' as const,
                    children: [
                      { field: 'assignee_uuid', op: 'eq' as const, value: scope.creditedTo },
                      {
                        combinator: 'AND' as const,
                        children: [
                          { field: 'assignee_uuid', op: 'is_empty' as const, value: null },
                          { field: 'closed_by', op: 'eq' as const, value: scope.creditedTo },
                        ],
                      },
                    ],
                  }]
                : []),
            ],
          },
          quick_filters: [],
        }
      }
      return EVERY_TICKET_FILTER
    case 'dashboard-open':
      return DASHBOARD_OPEN_FILTER
    default:
      return EVERY_TICKET_FILTER
  }
}

export function findBuiltinView(id: string): BuiltInView | null {
  // Accept the legacy `my-queue` id so bookmarks / shared URLs
  // from before the rename keep working. Resolves to MY_OPEN_VIEW.
  if (id === 'my-queue') return MY_OPEN_VIEW
  if (id === 'my-active') return MY_DAY_VIEW
  return BUILTIN_VIEWS.find((v) => v.id === id)
    ?? DASHBOARD_BUILTIN_VIEWS.find((v) => v.id === id)
    ?? null
}
