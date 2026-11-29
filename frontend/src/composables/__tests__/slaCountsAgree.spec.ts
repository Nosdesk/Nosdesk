/**
 * The list header's SLA counts, the SLA chips, SLA grouping and the row
 * colour read one definition, so over a mixed pool (closed tickets with
 * stopped clocks among them) each bucket has the same size everywhere.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { computed, effectScope } from 'vue'
import type { CardData } from '@nosdesk/core/sync/views/types'
import type { SlaPill } from '@nosdesk/core/types/sla'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'
import { deriveSlaState } from '@/composables/useSlaState'
import { useTicketsFilters, type SlaFilter } from '@/composables/useTicketsFilters'
import { useTicketsGrouping } from '@/composables/useTicketsGrouping'
import { useTicketsSummary } from '@/composables/useTicketsSummary'
import { rowSlaToneClass } from '@/utils/priorityHelpers'
import {
  applyWorkspaceCapabilities,
  resetWorkspaceCapabilities,
} from '@/composables/useWorkspaceCapabilities'

vi.mock('@/composables/useUsersDirectory', () => ({
  useUsersDirectory: () => ({ getUser: () => computed(() => undefined) }),
}))
vi.mock('@/i18n', () => ({
  translate: (key: string, _args: unknown, fallback?: string) => fallback ?? key,
}))

const NOW = '2026-05-04T11:40:00Z'

let nextId = 1
function card(category: WorkflowStateCategory, sla: Partial<SlaPill> | null): CardData {
  const id = nextId++
  return {
    id,
    number: id,
    title: `t${id}`,
    priority: 'medium',
    assignee_uuid: 'agent',
    workflow_state: { id, name: category, category },
    sla:
      sla === null
        ? null
        : {
            start_at: '2026-05-04T10:00:00Z',
            target_at: '2026-05-04T12:00:00Z',
            breached: false,
            paused: false,
            pill_color: 'green',
            ...sla,
          },
  } as unknown as CardData
}

// Each closed ticket here is what read as "breached" or "paused" in the
// header before: a stopped clock an older server called paused, or one
// that breached before it was closed.
const POOL: CardData[] = [
  card('active', { breached: true, pill_color: 'red' }),
  card('active', { target_at: '2026-05-04T11:00:00Z' }), // past target on the live clock
  card('backlog', { breached: true, paused: true, pill_color: 'red' }),
  card('active', {}), // last quarter: at risk
  card('active', { pill_color: 'amber', target_at: '2026-05-04T15:00:00Z' }), // server amber, live on track
  card('in_review', { paused: true, pill_color: 'amber' }),
  card('in_review', { paused: true, pill_color: 'amber' }),
  card('triage', { target_at: '2026-05-04T15:00:00Z' }),
  card('active', { met_at: '2026-05-04T10:20:00Z' }),
  card('active', null),
  card('done', { paused: true, pill_color: 'amber' }),
  card('done', { paused: true, pill_color: 'amber' }),
  card('done', { breached: true, paused: true, pill_color: 'red' }),
  card('cancelled', { paused: true, pill_color: 'amber' }),
  card('merged', { paused: true, pill_color: 'amber' }),
  // As 1.1.12 sends a finished ticket: paused for older clients, and stopped.
  card('done', { paused: true, stopped: true, pill_color: 'amber' }),
  card('done', { paused: true, stopped: true, breached: true, pill_color: 'red' }),
  card('done', null),
]

const EXPECTED: Record<SlaFilter, number> = {
  breached: 3,
  'at-risk': 1,
  paused: 2,
  'on-track': 3,
  none: 9,
}

beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers()
  vi.setSystemTime(new Date(NOW))
  // The SLA grouping is there only while the workspace has SLA.
  applyWorkspaceCapabilities({ sla_enabled: true })
})
afterEach(() => {
  vi.useRealTimers()
  resetWorkspaceCapabilities()
})

describe('SLA counts agree', () => {
  it('header, chips, groups and rows give each bucket the same size', () => {
    const scope = effectScope()
    scope.run(() => {
      const cards = computed(() => POOL)
      const { summary, segments } = useTicketsSummary(cards)
      const filters = useTicketsFilters()
      const grouping = useTicketsGrouping(() => 'all', () => 'sla')
      const groups = grouping.buckets(cards)

      const chip = (k: SlaFilter) => {
        filters.sla.value = new Set([k])
        return POOL.filter(filters.predicate.value)
      }
      const group = (k: SlaFilter) =>
        groups.value.find((b) => b.key === `sla:${k}`)?.cards.length ?? 0
      const rows = (k: SlaFilter) =>
        POOL.filter((c) => (deriveSlaState(c)?.bucket ?? 'none') === k).length

      for (const k of Object.keys(EXPECTED) as SlaFilter[]) {
        const shown = chip(k)
        expect(shown.length, `${k} chip`).toBe(EXPECTED[k])
        expect(group(k), `${k} group`).toBe(EXPECTED[k])
        expect(rows(k), `${k} rows`).toBe(EXPECTED[k])
        // Every row the chip shows renders in that chip's state.
        for (const c of shown) {
          expect(deriveSlaState(c)?.bucket ?? 'none').toBe(k)
        }
      }

      expect(summary.value.breached).toBe(EXPECTED.breached)
      expect(summary.value.atRisk).toBe(EXPECTED['at-risk'])
      expect(summary.value.paused).toBe(EXPECTED.paused)
      expect(segments.value.map((s) => s.label)).toEqual([
        '10 open',
        '3 breached',
        '1 at risk',
        '2 paused',
        '0 unassigned',
      ].filter((l) => !l.startsWith('0 ')))

      // The row stripe: red for breached, amber for at risk, none else.
      expect(POOL.filter((c) => rowSlaToneClass(c) === 'bg-rose-500')).toEqual(chip('breached'))
      expect(POOL.filter((c) => rowSlaToneClass(c) === 'bg-amber-500')).toEqual(chip('at-risk'))
    })
    scope.stop()
  })

  it('moves a ticket from on track to at risk on the shared tick, everywhere at once', () => {
    vi.setSystemTime(new Date('2026-05-04T11:00:00Z'))
    const scope = effectScope()
    scope.run(() => {
      const ticket = card('active', {})
      const cards = computed(() => [ticket])
      const { summary } = useTicketsSummary(cards)
      const filters = useTicketsFilters()
      filters.sla.value = new Set<SlaFilter>(['at-risk'])
      const groups = useTicketsGrouping(() => 'all', () => 'sla').buckets(cards)

      expect(summary.value.atRisk).toBe(0)
      expect(cards.value.filter(filters.predicate.value)).toHaveLength(0)
      expect(groups.value.map((b) => b.key)).toEqual(['sla:on-track'])
      expect(deriveSlaState(ticket)?.bucket).toBe('on-track')

      // 11:31: inside the last quarter of the 10:00 to 12:00 window.
      vi.advanceTimersByTime(31 * 60_000)
      expect(summary.value.atRisk).toBe(1)
      expect(cards.value.filter(filters.predicate.value)).toHaveLength(1)
      expect(groups.value.map((b) => b.key)).toEqual(['sla:at-risk'])
      expect(deriveSlaState(ticket)?.bucket).toBe('at-risk')
    })
    scope.stop()
  })
})
