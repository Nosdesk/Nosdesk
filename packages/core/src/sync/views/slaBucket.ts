/**
 * The one definition of a ticket's SLA state. The list header counts,
 * the SLA filter chips, SLA grouping and the row colour all read it, so
 * none of them can disagree. The backend's `SlaPill::bucket` is the same
 * rule for the dashboard counts.
 *
 * Precedence: breached, then at risk, then paused, then on track. A
 * finished ticket (done, cancelled, merged) is `none`: its clock has
 * stopped, so it is neither paused nor at risk.
 *
 * Derived live from `start_at`, `target_at` and `now`, as the row's
 * countdown is, so a ticket turns at risk or breached the moment the
 * row does. A frozen timer (paused, or met) gets no live derivation: the
 * server never clock-breaches one, so at risk and paused never overlap.
 */
import type { SlaTimer } from '../../types/sla'
import { TERMINAL_CATEGORIES } from '../../types/workflow'
import type { CardData } from './types'

/** Spelled as the SLA chips, the `?sla=` URL and saved views store it.
 * [`SLA_BUCKETS`] is the source of truth for those values. */
export type SlaBucket = 'breached' | 'at-risk' | 'paused' | 'on-track' | 'none'

/** Every bucket, in precedence order. The one list of SLA chip values. */
export const SLA_BUCKETS: readonly SlaBucket[] = ['breached', 'at-risk', 'paused', 'on-track', 'none']

/** The bucket of one timer as the server sent it. A timer whose clock
 * stopped (its ticket finished) is `none`. Met on time is on track. */
export function slaTimerBucket(sla: SlaTimer | null | undefined, now: number): SlaBucket {
  if (!sla || sla.stopped) return 'none'
  // The ticket's breach: any timer breached, as the notification said.
  if (sla.breached) return 'breached'
  if (sla.met_at) return 'on-track'
  // INTERIM(SLA clock enum on the wire, until app 1.2.0): a finished
  // ticket sends `paused` beside `stopped` for older apps, so `stopped`
  // is read first, above.
  if (sla.paused) return 'paused'
  const start = new Date(sla.start_at).getTime()
  const target = new Date(sla.target_at).getTime()
  const remaining = Math.floor((target - now) / 1000)
  // Past target on the live clock: breached now, ahead of the server's
  // breach job.
  if (remaining < 0) return 'breached'
  // Within the last quarter of the window.
  if (remaining * 4 < (target - start) / 1000) return 'at-risk'
  return 'on-track'
}

/** The bucket of a ticket. A finished ticket is `none` whatever its pill
 * says, so pills from an older server that report its stopped clock as
 * paused are read the same way. */
export function slaBucket(card: Pick<CardData, 'workflow_state' | 'sla'>, now: number): SlaBucket {
  if (TERMINAL_CATEGORIES.has(card.workflow_state.category)) return 'none'
  return slaTimerBucket(card.sla, now)
}
