/**
 * Which built-in view a saved view stands for.
 *
 * A saved view made from a built-in stores the built-in's id
 * (`filter.base_view`) and is shown with the built-in's current filter, so
 * a fix to the built-in reaches every copy. Views saved before the
 * reference existed hold only a copy of the built-in's filter as it was
 * then; nothing but "Save as view" ever wrote a ticket filter, so a stored
 * filter that matches a built-in's, current or past, is read as that
 * built-in. That keeps an old copy of My Open (no status predicate, just
 * `mine`) from listing closed work after My Open stopped doing so.
 *
 * The server rewrites those copies once (migration
 * 2026-11-28-100000_saved_view_builtin_references), stamping `base_view`,
 * so a migrated server never sends one. The read-time match stays for a
 * server that hasn't run it.
 *
 * Rule: a change to a built-in's filter adds the old filter to
 * LEGACY_FILTERS and a new migration of the same kind that rewrites saved
 * copies of it. `savedViewBuiltins.spec.ts` fails until both exist.
 */
import type { FilterGroup, FilterPredicate, FilterState, ViewShape } from './types'
import { BUILTIN_VIEWS, findBuiltinView, type BuiltInView } from './builtinViews'
import type { ChipState } from './chips'

/** Filters the built-ins used to have, by the view a copy of one now
 *  stands for. Before 1.1.0 the active views left out done and
 *  cancelled but not merged; before 1.1.12 My Open had no status
 *  predicate and All Tickets and Calendar had no predicate at all. */
const OLD_ACTIVE: FilterGroup = {
  combinator: 'AND',
  children: [{ field: 'workflow_state.category', op: 'not_in', value: ['done', 'cancelled'] }],
}
const NOTHING: FilterGroup = { combinator: 'AND', children: [] }
/** Triage before the triage stream redefined it. */
const OLD_TRIAGE: FilterGroup = {
  combinator: 'AND',
  children: [{ field: 'workflow_state.category', op: 'eq', value: 'triage' }],
}

/** INTERIM(server migration 2026-11-28-100000_saved_view_builtin_references, until the app's MIN_SERVER_VERSION reaches 1.2.0) */
export const LEGACY_FILTERS: ReadonlyArray<{ view: BuiltInView['id']; predicate: FilterGroup; quick: string[] }> = [
  { view: 'my-open', predicate: NOTHING, quick: ['mine'] },
  { view: 'my-open', predicate: OLD_ACTIVE, quick: ['mine'] },
  { view: 'my-day', predicate: NOTHING, quick: ['mine'] },
  { view: 'my-day', predicate: OLD_ACTIVE, quick: ['mine'] },
  { view: 'all-active', predicate: OLD_ACTIVE, quick: [] },
  { view: 'unassigned', predicate: OLD_ACTIVE, quick: ['unassigned'] },
  { view: 'overdue', predicate: OLD_ACTIVE, quick: ['overdue'] },
  { view: 'all-tickets', predicate: NOTHING, quick: [] },
  { view: 'calendar', predicate: NOTHING, quick: [] },
  { view: 'triage', predicate: OLD_TRIAGE, quick: [] },
]

function canonicalNode(node: FilterPredicate | FilterGroup): unknown {
  if ('combinator' in node) {
    return { c: node.combinator, k: (node.children ?? []).map(canonicalNode) }
  }
  const value = Array.isArray(node.value) ? [...node.value].map(String).sort() : node.value ?? null
  return { f: node.field, o: node.op, v: value }
}

function fingerprint(predicate: FilterGroup | undefined, quick: readonly string[] | undefined): string {
  return JSON.stringify({
    p: predicate ? canonicalNode(predicate) : null,
    q: [...(quick ?? [])].sort(),
  })
}

/** The built-in a saved filter stands for, or null when it is a filter of
 *  its own. `shape` breaks a tie between built-ins with the same filter
 *  (My Open and My day, All Tickets and Calendar). */
export function savedViewBase(
  filter: Partial<FilterState> | null | undefined,
  shape: Pick<ViewShape, 'type'> | null | undefined,
): BuiltInView | null {
  if (!filter || typeof filter !== 'object') return null
  if (typeof filter.base_view === 'string') {
    const named = findBuiltinView(filter.base_view)
    return named && BUILTIN_VIEWS.includes(named) ? named : null
  }
  if (typeof filter.text_query === 'string' && filter.text_query.trim() !== '') return null
  const print = fingerprint(filter.predicate, filter.quick_filters)
  const candidates: BuiltInView[] = []
  for (const view of BUILTIN_VIEWS) {
    if (fingerprint(view.filter.predicate, view.filter.quick_filters) === print) candidates.push(view)
  }
  for (const legacy of LEGACY_FILTERS) {
    if (fingerprint(legacy.predicate, legacy.quick) !== print) continue
    const view = findBuiltinView(legacy.view)
    if (view && !candidates.includes(view)) candidates.push(view)
  }
  if (candidates.length === 0) return null
  return candidates.find((v) => v.shape.type === shape?.type) ?? candidates[0]
}

/** The filter "Save as view" stores: the shown filter, a reference to
 *  the built-in it came from (when it did), and the chips. The predicate
 *  is a copy beside the reference for apps that don't read `base_view`.
 *  INTERIM(the reference alone, until app 1.2.0) */
export function filterForSaving(
  shown: FilterState,
  baseViewId: string | undefined,
  chips: Partial<ChipState>,
): FilterState {
  const out: FilterState = {
    predicate: shown.predicate,
    quick_filters: shown.quick_filters,
    scope: shown.scope,
    chips,
  }
  if (shown.text_query) out.text_query = shown.text_query
  const base = baseViewId ? findBuiltinView(baseViewId) : null
  if (base && BUILTIN_VIEWS.includes(base)) out.base_view = base.id
  return out
}
