/**
 * Client-side FilterState evaluator.
 *
 * Translates a FilterState into a `(card) => boolean` predicate
 * that the renderer applies before grouping and sorting. Filters
 * run client-side because:
 * - Sync groups already enforce authorization at the substrate
 *   level — a card the user shouldn't see is never in the pool.
 * - Re-running the predicate as the pool churns is cheap; sending
 *   filter changes round-trip to the server would block the UI.
 *
 * The operators, fields and quick filters it applies are the ones
 * `filterSchema.ts` lists; the server refuses to save any other.
 */
import type { CardData } from './types'
import type { FilterGroup, FilterPredicate, FilterState, QuickFilter } from './types'
import { isOverdue } from '../../utils/ticketDates'
import { durationMs, unsupportedFilterParts } from './filterSchema'
import { matchesTicketSearch } from './ticketSearch'

/**
 * Build a card predicate from a FilterState. Composes:
 * - The structured predicate tree.
 * - Quick filters (mine, unassigned, etc.).
 * - The free-text search.
 * Returns a closure suitable for `Array.prototype.filter`.
 *
 * A filter outside the schema (`filterSchema.ts`) matches nothing: an
 * unknown part can't be applied, and passing every ticket would show a
 * view as broader than it is. The list says so (`unsupportedFilterParts`).
 */
export function buildPredicate(
  filter: FilterState,
  context: { currentUserUuid: string | null },
): (card: CardData) => boolean {
  if (unsupportedFilterParts(filter).length > 0) return () => false
  const tree = (card: CardData) => evalGroup(filter.predicate, card)
  const quick = quickFilterPredicate(filter.quick_filters, context)
  const text = textPredicate(filter.text_query)
  return (card) => tree(card) && quick(card) && text(card)
}

/** Whether `card` matches a predicate tree on its own, without quick
 * filters or text. */
export function matchesGroup(group: FilterGroup, card: CardData): boolean {
  return evalGroup(group, card)
}

function evalGroup(group: FilterGroup, card: CardData): boolean {
  switch (group.combinator) {
    case 'AND':
      return group.children.every((child) =>
        isGroup(child) ? evalGroup(child, card) : evalPredicate(child, card),
      )
    case 'OR':
      return group.children.some((child) =>
        isGroup(child) ? evalGroup(child, card) : evalPredicate(child, card),
      )
    case 'NOT':
      return !group.children.some((child) =>
        isGroup(child) ? evalGroup(child, card) : evalPredicate(child, card),
      )
    default:
      return false
  }
}

function isGroup(child: FilterPredicate | FilterGroup): child is FilterGroup {
  return 'combinator' in child
}

function evalPredicate(p: FilterPredicate, card: CardData): boolean {
  const value = readField(p.field, card)
  switch (p.op) {
    case 'eq':
      return value === p.value
    case 'neq':
      return value !== p.value
    case 'in':
      return Array.isArray(p.value) && p.value.includes(value as never)
    case 'not_in':
      return Array.isArray(p.value) && !p.value.includes(value as never)
    case 'is_empty':
      return value == null || value === ''
    case 'is_not_empty':
      return value != null && value !== ''
    case 'has':
      return value != null
    case 'no':
      return value == null
    // Comparison operators for date and numeric predicates.
    case 'gt':
      return compareValues(value, p.value) > 0
    case 'lt':
      return compareValues(value, p.value) < 0
    case 'gte':
      return compareValues(value, p.value) >= 0
    case 'lte':
      return compareValues(value, p.value) <= 0
    case 'between':
      if (!Array.isArray(p.value) || p.value.length < 2) return true
      return (
        compareValues(value, p.value[0]) >= 0
        && compareValues(value, p.value[1]) <= 0
      )
    case 'changed_in_last': {
      const window = durationMs(p.value)
      const at = toComparableNumber(value)
      return window != null && at != null && at >= Date.now() - window
    }
    default:
      return false
  }
}

function compareValues(a: unknown, b: unknown): number {
  if (a == null && b == null) return 0
  if (a == null) return -1
  if (b == null) return 1
  const aTime = toComparableNumber(a)
  const bTime = toComparableNumber(b)
  if (aTime != null && bTime != null) return aTime - bTime
  return String(a).localeCompare(String(b))
}

// The server writes ticket timestamps without a zone, meaning UTC;
// `Date.parse` would read them as the browser's local time.
const ZONELESS_DATETIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/

function toComparableNumber(value: unknown): number | null {
  if (typeof value === 'number' && Number.isFinite(value)) return value
  if (typeof value === 'string') {
    const parsed = Date.parse(ZONELESS_DATETIME.test(value) ? `${value}Z` : value)
    if (!Number.isNaN(parsed)) return parsed
    const asNum = Number(value)
    if (!Number.isNaN(asNum)) return asNum
  }
  return null
}

/**
 * Field path resolution. Supports dotted paths like
 * `workflow_state.category` so the filter UI doesn't have to know
 * about the denormalised CardData shape.
 */
function readField(path: string, card: CardData): unknown {
  const parts = path.split('.')
  let cursor: unknown = card
  for (const part of parts) {
    if (cursor == null || typeof cursor !== 'object') return undefined
    cursor = (cursor as Record<string, unknown>)[part]
  }
  return cursor
}

function quickFilterPredicate(
  quickFilters: QuickFilter[],
  context: { currentUserUuid: string | null },
): (card: CardData) => boolean {
  if (quickFilters.length === 0) return () => true
  const checks: Array<(card: CardData) => boolean> = []
  for (const qf of quickFilters) {
    switch (qf) {
      case 'mine':
        checks.push((card) =>
          context.currentUserUuid != null &&
          card.assignee_uuid === context.currentUserUuid,
        )
        break
      case 'unassigned':
        checks.push((card) => card.assignee_uuid == null)
        break
      case 'overdue':
        // Past the end of the due day, so a ticket due today is not
        // overdue yet. `isOverdue` owns the rule.
        checks.push((card) => isOverdue(card))
        break
      case 'has_kb_gap':
        checks.push((card) => card.kb_gap_signal != null && card.kb_gap_signal !== 'none')
        break
      // The rest have nothing this evaluator can test: `sla_at_risk` is
      // the SLA chip's job, and a card carries no mentions, stars or
      // cycle memberships. The schema leaves them out, so a filter
      // naming one never gets here; should one, it matches nothing.
      default:
        checks.push(() => false)
    }
  }
  return (card) => checks.every((check) => check(card))
}

/** A saved filter's text matches as the list's search does
 *  (`matchesTicketSearch`), so the list has one text rule. */
function textPredicate(query: string | undefined): (card: CardData) => boolean {
  if (!query || query.trim().length === 0) return () => true
  const lower = query.trim().toLowerCase()
  return (card) => matchesTicketSearch(card, lower)
}
