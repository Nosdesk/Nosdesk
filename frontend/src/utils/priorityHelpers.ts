/**
 * Shared priority-related rendering helpers.
 *
 * The same priority-to-display logic was duplicated across the
 * tickets table and the preview pane, plus a couple of SLA tone
 * variants. Centralising it here means the `urgent` colour stays
 * consistent in every surface and a future palette change is one
 * file edit.
 */
import { translate } from '@/i18n'
import { PRIORITY_OPTIONS } from '@nosdesk/core/constants/ticketOptions'
import type { CardData, Priority } from '@nosdesk/core/sync/views/types'
import { slaBucket } from '@nosdesk/core/sync/views/slaBucket'
import { slaNow } from '@/composables/useSlaState'

/** PriorityIndicator only knows about three levels; collapse
 * `urgent` to `high` for that visualization, and `none` to null. */
export function priorityForBadge(p: Priority): 'low' | 'medium' | 'high' | null {
  if (p === 'urgent') return 'high'
  if (p === 'low' || p === 'medium' || p === 'high') return p
  return null
}

// Keyed by every priority, so adding one fails type-check here until it
// has a label and colours.
const PRIORITY_LABEL_FALLBACKS: Record<Priority, string> = {
  urgent: 'Urgent',
  high: 'High',
  medium: 'Medium',
  low: 'Low',
  none: 'No priority',
}

export function priorityLabel(p: Priority): string {
  return translate(`priority-${p}`, undefined, PRIORITY_LABEL_FALLBACKS[p])
}

/** Flat option rows for `CustomDropdown` / bulk pickers, from the one
 * list in `PRIORITY_OPTIONS` so every surface offers the same set. */
export function buildPriorityDropdownOptions(
  t: (key: string) => string,
): Array<{ value: Priority; label: string }> {
  return PRIORITY_OPTIONS.map((o) => ({ value: o.value, label: t(o.labelKey) }))
}

/** Subtle inline tint used in the title cell to make urgent /
 * high tickets visually pop in the table. Returns null for
 * everything else (no tint applied). */
const INLINE_PRIORITY_CLASS: Record<Priority, string | null> = {
  urgent: 'text-status-error',
  high: 'text-status-warning',
  medium: null,
  low: null,
  none: null,
}

export function inlinePriorityClass(p: Priority): string | null {
  return INLINE_PRIORITY_CLASS[p] ?? null
}

/** Pill tone class for the dedicated Priority pill in the preview
 * pane. Heavier styling than the inline tint — meant to read as
 * "this whole pill is the priority indicator." */
const PRIORITY_TONE_CLASS: Record<Priority, string> = {
  urgent: 'text-status-error',
  high: 'text-status-warning',
  medium: 'text-secondary',
  low: 'text-secondary',
  none: 'text-secondary',
}

export function priorityToneClass(p: Priority): string {
  return PRIORITY_TONE_CLASS[p] ?? 'text-secondary'
}

/** Leading row stripe encoding SLA urgency, used by the table.
 * Returns the bg class for the 3px strip, or an empty string when
 * the row has no SLA tone to communicate so we don't burn visual
 * budget on a transparent strip. Read from `slaBucket`, so the
 * stripe agrees with the SLA chips and the header counts. */
export function rowSlaToneClass(card: CardData, now: number = slaNow()): string {
  const bucket = slaBucket(card, now)
  if (bucket === 'breached') return 'bg-rose-500'
  if (bucket === 'at-risk') return 'bg-amber-500'
  return ''
}
