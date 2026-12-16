/**
 * How a request's state reads in Your requests and the admin list: one label
 * and one tone per state. "Received" until a person has read it; a shipped
 * request names its release when there is one.
 */
import type { FeedbackState } from '@nosdesk/core/services/bugReportsService'
import type { StatusPillTone } from '@/components/common/statusPillTone'

const TONES: Record<FeedbackState, StatusPillTone> = {
  received: 'neutral',
  seen: 'info',
  answered: 'accent',
  planned: 'info',
  shipped: 'positive',
  declined: 'neutral',
}

export function feedbackStateTone(state: FeedbackState): StatusPillTone {
  return TONES[state] ?? 'neutral'
}

/** The state's label: "Shipped in 1.2.1" when a shipped request names its
 *  release, the plain state otherwise. */
export function feedbackStateLabel(
  t: (key: string, args?: Record<string, string | number>) => string,
  state: FeedbackState,
  release?: string | null,
): string {
  if (state === 'shipped' && release) return t('help-requests-shipped-in', { release })
  if (state === 'planned' && release) return t('help-requests-planned-for', { release })
  return t(`help-state-${state}`)
}
