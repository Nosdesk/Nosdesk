/**
 * Links into the ticket list, and the list's reading of them.
 *
 * Every link into `/tickets` is built here and the list parses its URL
 * here, so the query vocabulary has one definition. A link always names
 * a view; its chips ride along as query params the list shows as filter
 * pills. The list drops any param this module doesn't know.
 *
 *   view       view id or saved-view uuid
 *   q          free-text chip
 *   status     workflow state ids, comma separated
 *   priority   priorities
 *   assignee   assignee uuids; `unassigned` for none
 *   requester  requester uuids
 *   sla        SLA states
 *   cycle      cycle ids
 *   from, to   a dashboard drill-down's time window
 *   outcome, credit   a dashboard drill-down's narrowing
 */
import type { LocationQuery, RouteLocationNormalized, RouteLocationRaw } from 'vue-router'
import {
  CHIP_KEYS,
  chipsAreEmpty,
  normaliseChips,
  type ChipKey,
  type ChipState,
} from '@nosdesk/core/sync/views/chips'
import type { DashboardDrillDownScope } from '@nosdesk/core/sync/views/builtinViews'

/** The ticket list's path, without a workspace slug (the router adds it). */
export const TICKET_LIST_PATH = '/tickets'
/** The ticket list's route name. Compare this, not the path, which
 *  carries the workspace slug on Cloud. */
export const TICKET_LIST_ROUTE_NAME = 'tickets'

/** The view a link that names none opens. */
export const DEFAULT_TICKET_VIEW = 'my-open'
/** The view an old link that carried chips but no view opens: the chips
 *  narrow the workspace's open work, not your own queue. */
export const CHIPS_DEFAULT_TICKET_VIEW = 'all-active'

/** Dashboard drill-downs whose list follows a time window. */
const TIME_SCOPED_VIEWS = new Set(['dashboard-created', 'dashboard-resolved'])
const DRILL_DOWN_VIEW_PREFIX = 'dashboard-'

const UNASSIGNED_TOKEN = 'unassigned'
/** Older links named the signed-in user as `current`. */
const CURRENT_USER_TOKEN = 'current'

const CHIP_PARAM: Record<ChipKey, string> = {
  text: 'q',
  status: 'status',
  priority: 'priority',
  assignee: 'assignee',
  requester: 'requester',
  sla: 'sla',
  cycle: 'cycle',
}

export interface TicketListLinkOptions {
  /** A built-in view id or a saved view's uuid. */
  view: string
  chips?: Partial<ChipState>
  /** A time-scoped dashboard drill-down's window. */
  window?: { from: string; to: string }
  /** A dashboard drill-down's narrowing. */
  scope?: DashboardDrillDownScope
}

/** The list's query for a link: the view, its drill-down params, then the
 *  chips that are set. */
export function ticketListQuery(options: TicketListLinkOptions): Record<string, string> {
  const query: Record<string, string> = { view: options.view }
  const drillDown = options.view.startsWith(DRILL_DOWN_VIEW_PREFIX)
  if (drillDown && options.window && TIME_SCOPED_VIEWS.has(options.view)) {
    query.from = options.window.from
    query.to = options.window.to
  }
  if (drillDown && options.scope?.doneOnly) query.outcome = 'done'
  if (drillDown && options.scope?.creditedTo) query.credit = options.scope.creditedTo
  const chips = normaliseChips(options.chips ?? {})
  for (const key of CHIP_KEYS) {
    const value = serialiseChip(key, chips)
    if (value) query[CHIP_PARAM[key]] = value
  }
  return query
}

/** A route location for the list. */
export function ticketListLink(options: TicketListLinkOptions): RouteLocationRaw {
  return { path: TICKET_LIST_PATH, query: ticketListQuery(options) }
}

/** The same link as a string, for props that take an href. */
export function ticketListHref(options: TicketListLinkOptions): string {
  const params = new URLSearchParams(ticketListQuery(options))
  return `${TICKET_LIST_PATH}?${params.toString()}`
}

function serialiseChip(key: ChipKey, chips: ChipState): string {
  switch (key) {
    case 'text':
      return chips.text.trim()
    case 'assignee':
      return chips.assignee.map((v) => (v === '' ? UNASSIGNED_TOKEN : v)).join(',')
    case 'status':
    case 'cycle':
      return chips[key].map(String).join(',')
    default:
      return chips[key].join(',')
  }
}

function first(raw: LocationQuery[string] | undefined): string | null {
  if (raw == null) return null
  if (Array.isArray(raw)) {
    const found = raw.find((v): v is string => typeof v === 'string')
    return found ?? null
  }
  return raw
}

function list(raw: LocationQuery[string] | undefined): string[] {
  if (raw == null) return []
  const joined = Array.isArray(raw)
    ? raw.filter((v): v is string => typeof v === 'string').join(',')
    : raw
  return joined
    .split(',')
    .map((v) => v.trim())
    .filter((v) => v.length > 0)
}

export interface ParsedTicketListQuery {
  view: string
  chips: ChipState
  window?: { from: string; to: string }
  scope: DashboardDrillDownScope
  /** The query as the list keeps it: the same reading, with defaults
   *  filled in and unknown params and values dropped. */
  canonical: Record<string, string>
}

/** Read the list's URL. Chip values a chip can't hold are dropped, an old
 *  link's `current` person is the signed-in user, and a URL naming no view
 *  opens the default one. */
export function parseTicketListQuery(
  query: LocationQuery,
  context: { currentUserUuid?: string | null } = {},
): ParsedTicketListQuery {
  const person = (values: string[]) =>
    values.flatMap((v) => (v !== CURRENT_USER_TOKEN ? [v] : context.currentUserUuid ? [context.currentUserUuid] : []))
  const chips = normaliseChips({
    text: first(query[CHIP_PARAM.text]) ?? '',
    status: list(query[CHIP_PARAM.status]),
    priority: list(query[CHIP_PARAM.priority]),
    assignee: person(list(query[CHIP_PARAM.assignee])).map((v) => (v === UNASSIGNED_TOKEN ? '' : v)),
    requester: person(list(query[CHIP_PARAM.requester])),
    sla: list(query[CHIP_PARAM.sla]),
    cycle: list(query[CHIP_PARAM.cycle]),
  })
  const named = first(query.view)?.trim() ?? ''
  const view = named || (chipsAreEmpty(chips) ? DEFAULT_TICKET_VIEW : CHIPS_DEFAULT_TICKET_VIEW)
  const from = first(query.from)
  const to = first(query.to)
  const window = from && to ? { from, to } : undefined
  const credit = first(query.credit)
  const scope: DashboardDrillDownScope = {
    doneOnly: first(query.outcome) === 'done',
    creditedTo: credit || undefined,
  }
  const canonical = ticketListQuery({ view, chips, window, scope })
  return {
    view,
    chips,
    window: canonical.from ? window : undefined,
    scope: view.startsWith(DRILL_DOWN_VIEW_PREFIX) ? scope : {},
    canonical,
  }
}

/** Whether a route's query is already the given canonical query. */
export function isCanonicalQuery(query: LocationQuery, canonical: Record<string, string>): boolean {
  const keys = Object.keys(query)
  if (keys.length !== Object.keys(canonical).length) return false
  return keys.every((k) => typeof query[k] === 'string' && query[k] === canonical[k])
}

/** Whether a query carries any chip param. */
export function hasChipParams(query: LocationQuery): boolean {
  return CHIP_KEYS.some((k) => query[CHIP_PARAM[k]] != null)
}

/**
 * Router guard: a bare `/tickets` (the nav entry) opens the default view.
 * Done here, as the navigation is made, rather than by the list after it
 * lands, so tapping Tickets while the list shows replaces the entry in
 * place and adds no history step for back (or iOS swipe-back) to walk.
 */
export function canonicalTicketListEntry(
  to: RouteLocationNormalized,
  from: RouteLocationNormalized,
): RouteLocationRaw | undefined {
  if (to.name !== TICKET_LIST_ROUTE_NAME || Object.keys(to.query).length > 0) return undefined
  return {
    path: to.path,
    query: ticketListQuery({ view: DEFAULT_TICKET_VIEW }),
    hash: to.hash,
    replace: from.name === TICKET_LIST_ROUTE_NAME,
  }
}
