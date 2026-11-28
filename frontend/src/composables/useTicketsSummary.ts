/**
 * Per-queue summary stats for the tickets header. Computes the
 * "12 open · 3 paused · 2 breached" line that gives a tech an
 * immediate read on what they're walking into.
 *
 * Reads from the post-view-filter card set (not the post-chip
 * set) so the numbers describe the queue itself, not the
 * temporarily filtered view of it. That's what users actually
 * care about: "how big is My Queue?" — not "how big is My
 * Queue right now while I'm hiding the closed ones."
 */
import { computed, type ComputedRef } from 'vue'
import { TERMINAL_CATEGORIES } from '@nosdesk/core/types/workflow'
import { slaBucket } from '@nosdesk/core/sync/views/slaBucket'
import type { CardData } from '@nosdesk/core/sync/views/types'
import { slaNow, useSlaNow } from '@/composables/useSlaState'

export interface QueueSummary {
  total: number
  open: number
  closed: number
  /** SLA counts by `slaBucket`, the same buckets the SLA chips filter
   * on. A finished ticket is in none of them. */
  breached: number
  atRisk: number
  paused: number
  unassigned: number
}

export interface UseTicketsSummary {
  summary: ComputedRef<QueueSummary>
  /** Compact display segments — only includes the categories
   * that have a non-zero count, so we don't render "0 paused"
   * noise. Each segment is a tone-tagged label so the header
   * can colour critical numbers (breached) differently. */
  segments: ComputedRef<{ label: string; tone: 'default' | 'amber' | 'red' }[]>
}

export function useTicketsSummary(
  cards: ComputedRef<CardData[]>,
  now: () => number = slaNow,
): UseTicketsSummary {
  useSlaNow()
  const summary = computed<QueueSummary>(() => {
    let open = 0
    let closed = 0
    let breached = 0
    let atRisk = 0
    let paused = 0
    let unassigned = 0
    const at = now()
    for (const c of cards.value) {
      if (TERMINAL_CATEGORIES.has(c.workflow_state.category)) closed++
      else open++
      const bucket = slaBucket(c, at)
      if (bucket === 'breached') breached++
      else if (bucket === 'at-risk') atRisk++
      else if (bucket === 'paused') paused++
      if (!c.assignee_uuid) unassigned++
    }
    return { total: cards.value.length, open, closed, breached, atRisk, paused, unassigned }
  })

  const segments = computed<{ label: string; tone: 'default' | 'amber' | 'red' }[]>(() => {
    const s = summary.value
    const out: { label: string; tone: 'default' | 'amber' | 'red' }[] = []
    out.push({ label: `${s.open} open`, tone: 'default' })
    if (s.breached > 0) out.push({ label: `${s.breached} breached`, tone: 'red' })
    if (s.atRisk > 0) out.push({ label: `${s.atRisk} at risk`, tone: 'amber' })
    if (s.paused > 0) out.push({ label: `${s.paused} paused`, tone: 'default' })
    if (s.unassigned > 0) out.push({ label: `${s.unassigned} unassigned`, tone: 'default' })
    return out
  })

  return { summary, segments }
}
