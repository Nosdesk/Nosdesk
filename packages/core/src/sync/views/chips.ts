/**
 * The ticket list's chips: the header's filter pills, as one object.
 *
 * The list's URL carries them (`ticketListLink` writes them, the list's
 * route parser reads them), a saved view stores them in its filter, and
 * the header edits them. Every one of those reads the shape defined here,
 * so a chip is serialised one way everywhere.
 *
 * Within a chip the values are alternatives (status A or B); across chips
 * all must hold (status A and priority high).
 */
import type { TicketPriority } from '../../constants/ticketOptions'

export const SLA_CHIP_VALUES = ['breached', 'at-risk', 'on-track', 'paused', 'none'] as const
export type SlaChip = (typeof SLA_CHIP_VALUES)[number]

export const PRIORITY_CHIP_VALUES: readonly TicketPriority[] = ['urgent', 'high', 'medium', 'low', 'none']

export interface ChipState {
  /** Free text: the ticket's title, number, or requester's name or email. */
  text: string
  /** Workflow state ids. */
  status: number[]
  priority: TicketPriority[]
  /** Assignee uuids; the empty string stands for unassigned. */
  assignee: string[]
  /** Requester uuids. */
  requester: string[]
  sla: SlaChip[]
  cycle: number[]
}

/** The chip names, in the order the URL and the header list them. */
export const CHIP_KEYS = ['text', 'status', 'priority', 'assignee', 'requester', 'sla', 'cycle'] as const
export type ChipKey = (typeof CHIP_KEYS)[number]

export function emptyChips(): ChipState {
  return { text: '', status: [], priority: [], assignee: [], requester: [], sla: [], cycle: [] }
}

export function chipsAreEmpty(chips: ChipState): boolean {
  return (
    chips.text.trim() === ''
    && chips.status.length === 0
    && chips.priority.length === 0
    && chips.assignee.length === 0
    && chips.requester.length === 0
    && chips.sla.length === 0
    && chips.cycle.length === 0
  )
}

function uniq<T>(values: T[]): T[] {
  return [...new Set(values)]
}

function ints(raw: unknown): number[] {
  if (!Array.isArray(raw)) return []
  return uniq(
    raw
      .map((v) => (typeof v === 'string' && v.trim() !== '' ? Number(v) : v))
      .filter((v): v is number => typeof v === 'number' && Number.isInteger(v)),
  )
}

function strings(raw: unknown): string[] {
  if (!Array.isArray(raw)) return []
  return uniq(raw.filter((v): v is string => typeof v === 'string'))
}

function oneOf<T extends string>(raw: unknown, allowed: readonly T[]): T[] {
  return strings(raw).filter((v): v is T => (allowed as readonly string[]).includes(v))
}

/** A ChipState from anything stored or sent: missing chips are empty and
 * values a chip can't hold are dropped. */
export function normaliseChips(raw: unknown): ChipState {
  if (raw == null || typeof raw !== 'object') return emptyChips()
  const r = raw as Record<string, unknown>
  return {
    text: typeof r.text === 'string' ? r.text : '',
    status: ints(r.status),
    priority: oneOf(r.priority, PRIORITY_CHIP_VALUES),
    assignee: strings(r.assignee),
    requester: strings(r.requester).filter((v) => v !== ''),
    sla: oneOf(r.sla, SLA_CHIP_VALUES),
    cycle: ints(r.cycle),
  }
}

/** The chips that are set, for storing: an unset chip is left out. */
export function compactChips(chips: ChipState): Partial<ChipState> {
  const out: Partial<ChipState> = {}
  if (chips.text.trim() !== '') out.text = chips.text.trim()
  if (chips.status.length > 0) out.status = [...chips.status]
  if (chips.priority.length > 0) out.priority = [...chips.priority]
  if (chips.assignee.length > 0) out.assignee = [...chips.assignee]
  if (chips.requester.length > 0) out.requester = [...chips.requester]
  if (chips.sla.length > 0) out.sla = [...chips.sla]
  if (chips.cycle.length > 0) out.cycle = [...chips.cycle]
  return out
}

/** Whether two chip states select the same tickets (order aside). */
export function chipsEqual(a: ChipState, b: ChipState): boolean {
  const same = <T>(x: T[], y: T[]) => x.length === y.length && x.every((v) => y.includes(v))
  return (
    a.text.trim() === b.text.trim()
    && same(a.status, b.status)
    && same(a.priority, b.priority)
    && same(a.assignee, b.assignee)
    && same(a.requester, b.requester)
    && same(a.sla, b.sla)
    && same(a.cycle, b.cycle)
  )
}
