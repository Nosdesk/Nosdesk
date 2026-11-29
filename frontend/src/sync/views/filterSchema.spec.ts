import { afterEach, describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { FILTER_SCHEMA, unsupportedFilterParts } from '@nosdesk/core/sync/views/filterSchema'
import { buildPredicate } from '@nosdesk/core/sync/views/filter'
import {
  BUILTIN_VIEWS,
  DASHBOARD_BUILTIN_VIEWS,
  resolveDashboardViewFilter,
} from '@nosdesk/core/sync/views/builtinViews'
import { CHIP_KEYS, PRIORITY_CHIP_VALUES } from '@nosdesk/core/sync/views/chips'
import { SLA_BUCKETS } from '@nosdesk/core/sync/views/slaBucket'
import type { CardData, FilterState } from '@nosdesk/core/sync/views/types'
import type { SyncTicket } from '@/sync/stores/tickets'
import { toCardData } from './cardData'

const scope = { project_ids: 'all', cycle_ids: 'all', group_ids: 'all', include_archived: false } as const

function card(extra: Partial<CardData> = {}): CardData {
  return {
    id: 1,
    number: 1,
    title: 'Printer jam',
    workflow_state: { id: 1, name: 'Open', category: 'active', color: 'gray' },
    priority: 'high',
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-27T12:00:00Z',
    last_activity_at: '2026-11-27T12:00:00Z',
    ...extra,
  }
}

function filter(children: unknown[], quick: string[] = []): FilterState {
  return { predicate: { combinator: 'AND', children }, quick_filters: quick, scope } as unknown as FilterState
}

const keep = (f: FilterState, c: CardData = card()) => buildPredicate(f, { currentUserUuid: 'me' })(c)

afterEach(() => vi.useRealTimers())

describe('the saved-filter schema', () => {
  it('is the one the server checks', () => {
    const path = resolve(__dirname, '../../../../backend/src/handlers/saved_views/filter_schema.json')
    expect(JSON.parse(readFileSync(path, 'utf8'))).toEqual(FILTER_SCHEMA)
  })

  it('names every built-in a saved view can stand for, and every chip', () => {
    expect([...FILTER_SCHEMA.base_views]).toEqual(BUILTIN_VIEWS.map((v) => v.id))
    expect(Object.keys(FILTER_SCHEMA.chips)).toEqual([...CHIP_KEYS])
    expect(FILTER_SCHEMA.chips.priority).toEqual([...PRIORITY_CHIP_VALUES])
    expect(FILTER_SCHEMA.chips.sla).toEqual([...SLA_BUCKETS])
  })

  it('holds every built-in filter, so none is refused or shown as unsupported', () => {
    for (const view of [...BUILTIN_VIEWS, ...DASHBOARD_BUILTIN_VIEWS]) {
      expect(unsupportedFilterParts(view.filter), view.id).toEqual([])
    }
    const window = resolveDashboardViewFilter('dashboard-resolved', 'a', 'b', { doneOnly: true, creditedTo: 'u' })
    expect(unsupportedFilterParts(window)).toEqual([])
  })
})

describe('the schema fields', () => {
  it('are all on the card the list filters, so none reads as absent on every ticket', () => {
    const synced = {
      id: 1, number: 1, uuid: 'u', title: 't', workflow_state_id: 1,
      workflow_state: { id: 1, name: 'Open', category: 'active', color: 'gray' },
      priority: 'none', spam_suspected: false, approval_state: null,
      requester_uuid: null, assignee_uuid: null, category_id: null, triage_state: null,
      due_date: null, start_date: null, due_time: null, start_time: null, rank: null,
      estimate_minutes: null, kb_gap_signal: 'none', affected_devices: null, cycle_id: null,
      created_at: 'c', updated_at: 'u', last_activity_at: 'l', closed_at: null, closed_by: null,
      sla: null, recurrence_rule: null, recurrence_template_id: null,
    } as unknown as SyncTicket
    const card = toCardData(synced) as unknown as Record<string, Record<string, unknown>>
    const missing = FILTER_SCHEMA.fields.filter((field) => {
      const [head, tail] = field.split('.')
      if (!(head in card)) return true
      return tail !== undefined && !(tail in card[head])
    })
    expect(missing).toEqual([])
  })
})

describe('a filter part the evaluator cannot apply', () => {
  const cases: Array<[string, FilterState]> = [
    ['an unknown operator', filter([{ field: 'priority', op: 'contains', value: 'h' }])],
    ['a field cards do not carry', filter([{ field: 'tag_ids', op: 'has', value: 3 }])],
    ['a quick filter with nothing to test', filter([], ['sla_at_risk'])],
    ['an unknown quick filter', filter([], ['made_up'])],
    ['a chip value of the wrong type', { ...filter([]), chips: { status: ['open'] } } as unknown as FilterState],
    ['a chip value it does not know', { ...filter([]), chips: { sla: ['late'] } } as unknown as FilterState],
    ['a narrowed scope', { ...filter([]), scope: { ...scope, project_ids: [9] } } as FilterState],
  ]

  for (const [name, f] of cases) {
    it(`matches no ticket and is reported: ${name}`, () => {
      expect(unsupportedFilterParts(f)).not.toEqual([])
      expect(keep(f)).toBe(false)
    })
  }
})

describe('filter parts the evaluator applies', () => {
  it('changed_in_last keeps what changed within the window', () => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-11-28T00:00:00Z'))
    const f = filter([{ field: 'updated_at', op: 'changed_in_last', value: '1d' }])
    expect(unsupportedFilterParts(f)).toEqual([])
    expect(keep(f, card({ updated_at: '2026-11-27T12:00:00Z' }))).toBe(true)
    expect(keep(f, card({ updated_at: '2026-11-20T12:00:00Z' }))).toBe(false)
  })

  it("a saved text_query matches as the list's search does: title or ticket number", () => {
    const f = { ...filter([]), text_query: '#42' } as FilterState
    expect(keep(f, card({ number: 42, title: 'Boiler' }))).toBe(true)
    expect(keep(f, card({ number: 7, title: 'Boiler' }))).toBe(false)
  })

  it('has_kb_gap keeps tickets with a knowledge-gap signal', () => {
    const f = filter([], ['has_kb_gap'])
    expect(keep(f, card({ kb_gap_signal: 'weak' }))).toBe(true)
    expect(keep(f, card({ kb_gap_signal: 'none' }))).toBe(false)
  })
})
