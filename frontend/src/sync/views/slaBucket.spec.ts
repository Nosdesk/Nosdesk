/**
 * `slaBucket`, the one definition of a ticket's SLA state, case by case,
 * and the row's derived state agreeing with it on every case.
 */
import { describe, expect, it } from 'vitest'
import { SLA_BUCKETS, slaBucket, type SlaBucket } from '@nosdesk/core/sync/views/slaBucket'
import type { CardData } from '@nosdesk/core/sync/views/types'
import type { SlaPill } from '@nosdesk/core/types/sla'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'
import { deriveSlaState, deriveSlaTimers } from '@/composables/useSlaState'

// A two-hour window, 10:00 to 12:00.
const START = '2026-05-04T10:00:00Z'
const TARGET = '2026-05-04T12:00:00Z'
const at = (hhmm: string) => Date.parse(`2026-05-04T${hhmm}:00Z`)

function card(category: WorkflowStateCategory, sla: Partial<SlaPill> | null): CardData {
  return {
    id: 1,
    title: 't',
    workflow_state: { id: 1, name: category, category },
    sla:
      sla === null
        ? null
        : {
            start_at: START,
            target_at: TARGET,
            breached: false,
            paused: false,
            pill_color: 'green',
            ...sla,
          },
  } as unknown as CardData
}

const CASES: [string, CardData, number, SlaBucket][] = [
  ['no SLA', card('active', null), at('11:00'), 'none'],
  ['done, stopped clock an older server calls paused', card('done', { paused: true, pill_color: 'amber' }), at('11:00'), 'none'],
  ['cancelled, stopped clock an older server calls paused', card('cancelled', { paused: true, pill_color: 'amber' }), at('11:00'), 'none'],
  ['merged, stopped clock an older server calls paused', card('merged', { paused: true, pill_color: 'amber' }), at('11:00'), 'none'],
  ['done after a breach', card('done', { breached: true, paused: true, pill_color: 'red' }), at('13:00'), 'none'],
  ['done, stopped clock', card('done', { stopped: true }), at('13:00'), 'none'],
  ['done, as 1.1.12 sends it: paused and stopped', card('done', { paused: true, stopped: true, pill_color: 'amber' }), at('11:00'), 'none'],
  ['stopped clock on a card still showing an open state', card('active', { stopped: true }), at('11:00'), 'none'],
  ['stopped wins over paused on a card still showing an open state', card('in_review', { paused: true, stopped: true, pill_color: 'amber' }), at('11:00'), 'none'],
  ['breached', card('active', { breached: true, pill_color: 'red' }), at('13:00'), 'breached'],
  ['breached while paused', card('backlog', { breached: true, paused: true, pill_color: 'red' }), at('13:00'), 'breached'],
  ['breached, counting down to the next target', card('active', { breached: true, pill_color: 'red' }), at('10:30'), 'breached'],
  ['past target on the live clock', card('active', {}), at('12:01'), 'breached'],
  ['inside the last quarter', card('active', {}), at('11:40'), 'at-risk'],
  ['inside the last quarter, server colour still green', card('active', { pill_color: 'green' }), at('11:31'), 'at-risk'],
  ['exactly a quarter left', card('active', {}), at('11:30'), 'on-track'],
  ['server colour amber, live clock on track', card('active', { pill_color: 'amber' }), at('10:30'), 'on-track'],
  ['paused, server colour amber', card('in_review', { paused: true, pill_color: 'amber' }), at('11:40'), 'paused'],
  ['paused past its target', card('in_review', { paused: true, pill_color: 'amber' }), at('13:00'), 'paused'],
  ['met on time', card('active', { met_at: '2026-05-04T10:30:00Z' }), at('13:00'), 'on-track'],
  ['met on time, now paused', card('in_review', { met_at: '2026-05-04T10:30:00Z', paused: true }), at('13:00'), 'on-track'],
  ['on track', card('triage', {}), at('10:30'), 'on-track'],
]

describe('slaBucket', () => {
  it.each(CASES)('%s', (_name, c, now, expected) => {
    expect(slaBucket(c, now)).toBe(expected)
  })

  it.each(CASES.filter(([, c]) => c.sla))('row state agrees: %s', (_name, c, now, expected) => {
    expect(deriveSlaState(c, now)!.bucket).toBe(expected)
  })

  it('colours a row by its bucket alone', () => {
    const tones = new Map<SlaBucket, Set<string>>()
    for (const [, c, now] of CASES) {
      const state = deriveSlaState(c, now)
      if (!state) continue
      const seen = tones.get(state.bucket) ?? new Set<string>()
      seen.add(state.toneClass)
      tones.set(state.bucket, seen)
    }
    for (const [bucket, seen] of tones) expect([...seen], bucket).toHaveLength(1)
    expect(tones.size).toBe(SLA_BUCKETS.length)
  })

  it('lists every bucket once, in precedence order', () => {
    expect(SLA_BUCKETS).toEqual(['breached', 'at-risk', 'paused', 'on-track', 'none'])
  })

  it('reads a finished pill as 1.1.12 sends it, paused and stopped, as stopped without its card', () => {
    // The ticket detail sidebar and the preview pane's stacked timers see
    // only the pill.
    const timer = { start_at: START, target_at: TARGET, breached: false, paused: true, stopped: true, pill_color: 'amber' as const }
    const state = deriveSlaState({ ...timer, response: timer, resolution: timer }, at('11:00'))
    expect(state?.bucket).toBe('none')
    expect(state?.paused).toBe(false)
    expect(state?.statusLabel).toBe('Stopped')
    const { response, resolution } = deriveSlaTimers({ ...timer, response: timer, resolution: timer }, at('11:00'))
    expect([response?.bucket, resolution?.bucket]).toEqual(['none', 'none'])
    expect([response?.paused, resolution?.paused]).toEqual([false, false])
  })

  it('stops both stacked timers of a finished ticket an older server calls paused', () => {
    const paused = { start_at: START, target_at: TARGET, breached: false, paused: true, pill_color: 'amber' as const }
    const c = card('done', { paused: true, pill_color: 'amber', response: paused, resolution: paused })
    const { response, resolution } = deriveSlaTimers(c, at('11:00'))
    expect([response?.bucket, resolution?.bucket]).toEqual(['none', 'none'])
    expect([response?.paused, resolution?.paused]).toEqual([false, false])
    // An open card's timers keep their own state.
    const open = deriveSlaTimers(card('in_review', { paused: true, response: paused }), at('11:00'))
    expect(open.response?.bucket).toBe('paused')
  })

  it('never calls a finished ticket paused', () => {
    for (const [, c, now] of CASES) {
      if (c.workflow_state.category === 'done' || c.workflow_state.category === 'cancelled') {
        expect(slaBucket(c, now)).toBe('none')
        expect(deriveSlaState(c, now)?.paused).toBe(false)
      }
    }
  })
})
