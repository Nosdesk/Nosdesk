/**
 * What a saved ticket filter may hold.
 *
 * One schema for the client's evaluator (`filter.ts`) and the server,
 * which refuses to save a filter outside it. The server reads
 * `backend/src/handlers/saved_views/filter_schema.json`; this is the same
 * schema, and a spec fails when the two differ. A filter outside it is
 * not evaluated: the list says the view uses a filter it can't apply,
 * rather than letting an unknown part pass every ticket or none.
 *
 * INTERIM(1.2 shared contracts, with the JSON as the only copy and imported here)
 */

export const FILTER_SCHEMA = {
  keys: ['predicate', 'quick_filters', 'scope', 'text_query', 'base_view', 'chips'],
  combinators: ['AND', 'OR', 'NOT'],
  operators: [
    'eq', 'neq', 'in', 'not_in', 'has', 'no', 'gt', 'lt', 'gte', 'lte', 'between',
    'is_empty', 'is_not_empty', 'changed_in_last',
  ],
  list_operators: ['in', 'not_in'],
  fields: [
    'id', 'number', 'title', 'priority', 'spam_suspected', 'approval_state',
    'workflow_state.id', 'workflow_state.name', 'workflow_state.category',
    'assignee_uuid', 'requester_uuid', 'closed_by',
    'due_date', 'start_date', 'due_time', 'start_time', 'created_at', 'updated_at',
    'closed_at', 'last_activity_at', 'estimate_minutes',
    'cycle_id', 'triage_state', 'category_id', 'kb_gap_signal',
  ],
  quick_filters: ['mine', 'unassigned', 'overdue', 'has_kb_gap'],
  scope: { project_ids: 'all', cycle_ids: 'all', group_ids: 'all', include_archived: false },
  base_views: [
    'my-open', 'my-day', 'all-active', 'all-tickets', 'unassigned', 'overdue', 'triage',
    'awaiting-approval', 'calendar',
  ],
  // Each chip's value: a string, a list of integers or strings, or a list
  // drawn from the values given.
  chips: {
    text: 'string',
    status: 'integers',
    priority: ['urgent', 'high', 'medium', 'low', 'none'],
    assignee: 'strings',
    requester: 'strings',
    sla: ['breached', 'at-risk', 'on-track', 'paused', 'none'],
    cycle: 'integers',
  },
  duration_pattern: '^[1-9][0-9]{0,4}[mhdw]$',
  max_depth: 8,
} as const

const DURATION = new RegExp(FILTER_SCHEMA.duration_pattern)
const MINUTES_PER_UNIT = { m: 1, h: 60, d: 60 * 24, w: 60 * 24 * 7 } as const

/** A `changed_in_last` value (`30m`, `24h`, `7d`, `2w`) in milliseconds,
 *  or null when it isn't one. */
export function durationMs(value: unknown): number | null {
  if (typeof value !== 'string' || !DURATION.test(value)) return null
  const unit = value.slice(-1) as keyof typeof MINUTES_PER_UNIT
  return Number(value.slice(0, -1)) * MINUTES_PER_UNIT[unit] * 60_000
}

function has(list: readonly string[], value: unknown): boolean {
  return typeof value === 'string' && list.includes(value)
}

function isObject(value: unknown): value is Record<string, unknown> {
  return value != null && typeof value === 'object' && !Array.isArray(value)
}

/**
 * The parts of a filter outside the schema, as short descriptions
 * (`operator "contains"`); empty when the whole filter is supported.
 */
export function unsupportedFilterParts(filter: unknown): string[] {
  const out: string[] = []
  if (!isObject(filter)) return ['filter']
  for (const key of Object.keys(filter)) {
    if (!has(FILTER_SCHEMA.keys, key)) out.push(`key "${key}"`)
  }
  // Both are required: clients before 1.1.12 evaluate them unchecked.
  node(filter.predicate, 1, out)
  const quick = filter.quick_filters
  if (!Array.isArray(quick)) out.push('quick_filters')
  else for (const q of quick) if (!has(FILTER_SCHEMA.quick_filters, q)) out.push(`quick filter "${String(q)}"`)
  if (filter.scope !== undefined) {
    if (!isObject(filter.scope)) out.push('scope')
    else {
      for (const [k, v] of Object.entries(filter.scope)) {
        const expected = (FILTER_SCHEMA.scope as Record<string, unknown>)[k]
        if (expected === undefined || v !== expected) out.push(`scope "${k}"`)
      }
    }
  }
  if (filter.text_query !== undefined && typeof filter.text_query !== 'string') out.push('text_query')
  if (filter.base_view !== undefined && !has(FILTER_SCHEMA.base_views, filter.base_view)) {
    out.push(`base view "${String(filter.base_view)}"`)
  }
  if (filter.chips !== undefined) {
    if (!isObject(filter.chips)) out.push('chips')
    else {
      for (const [k, v] of Object.entries(filter.chips)) {
        const kind = (FILTER_SCHEMA.chips as Record<string, string | readonly string[]>)[k]
        if (kind === undefined) out.push(`chip "${k}"`)
        else if (!chipValueFits(kind, v)) out.push(`value of chip "${k}"`)
      }
    }
  }
  return out
}

function chipValueFits(kind: string | readonly string[], value: unknown): boolean {
  if (kind === 'string') return typeof value === 'string'
  if (!Array.isArray(value)) return false
  if (kind === 'integers') return value.every((v) => Number.isInteger(v))
  if (kind === 'strings') return value.every((v) => typeof v === 'string')
  return value.every((v) => typeof v === 'string' && kind.includes(v))
}

function node(value: unknown, depth: number, out: string[]): void {
  if (depth > FILTER_SCHEMA.max_depth) {
    out.push('nesting')
    return
  }
  if (!isObject(value)) {
    out.push('predicate')
    return
  }
  if ('combinator' in value) {
    if (!has(FILTER_SCHEMA.combinators, value.combinator)) out.push(`combinator "${String(value.combinator)}"`)
    if (!Array.isArray(value.children)) out.push('children')
    else for (const child of value.children) node(child, depth + 1, out)
    return
  }
  const { field, op, value: operand } = value
  if (!has(FILTER_SCHEMA.fields, field)) out.push(`field "${String(field)}"`)
  if (!has(FILTER_SCHEMA.operators, op)) {
    out.push(`operator "${String(op)}"`)
    return
  }
  if (has(FILTER_SCHEMA.list_operators, op) && !Array.isArray(operand)) out.push(`value of "${String(op)}"`)
  if (op === 'between' && !(Array.isArray(operand) && operand.length === 2)) out.push('value of "between"')
  if (op === 'changed_in_last' && durationMs(operand) == null) out.push('value of "changed_in_last"')
}
