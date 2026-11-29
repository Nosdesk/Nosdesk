import type { CardData } from '@nosdesk/core/sync/views/types'
import { slaBucket } from '@nosdesk/core/sync/views/slaBucket'
import { toCalendarDateString } from '@nosdesk/core/utils/dateMath'
import type { CalendarOverlay } from './calendarTypes'

export interface SlaOverlayOptions {
  /** The workspace has SLA (on, with a policy). Without it the calendar
   *  marks no SLA dates, whatever pills the cards still hold. */
  slaEnabled: boolean
  /** The SLA clock's now, in ms. */
  now: number
  /** The zone whose days the calendar shows. */
  timezone: string
  label: (fell: boolean, card: CardData) => string
  href: (card: CardData) => string
}

/** The SLA target dates the tickets calendar marks: one per card whose next
 *  target is coming up or fell, on the day it falls in the calendar's zone. */
export function slaCalendarOverlays(
  cards: readonly CardData[],
  opts: SlaOverlayOptions,
): CalendarOverlay[] {
  if (!opts.slaEnabled) return []
  const out: CalendarOverlay[] = []
  for (const card of cards) {
    const sla = card.sla
    // A paused or finished ticket's target isn't coming up.
    if (!sla || sla.paused || slaBucket(card, opts.now) === 'none') continue
    const target = new Date(sla.target_at)
    if (Number.isNaN(target.getTime())) continue
    // `target_at` is the next unmet target; `breached` is the ticket's.
    // Mark the date breached only when this target is the one that fell.
    const fell = sla.breached && (!!sla.met_at || target.getTime() < opts.now)
    out.push({
      id: `sla:${card.id}`,
      // The day the target falls on where the calendar's today is.
      date: toCalendarDateString(target, opts.timezone),
      kind: 'sla_breach',
      label: opts.label(fell, card),
      href: opts.href(card),
    })
  }
  return out
}
