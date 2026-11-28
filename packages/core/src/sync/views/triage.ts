/**
 * Awaiting triage: the one definition the Triage view, the nav badge and the
 * ticket's triage banner all read. The server keeps the same rule in
 * `backend/src/services/triage.rs`, which also decides how a ticket gets in
 * and out of triage.
 *
 * A ticket waits for triage when it isn't done, cancelled or merged, isn't
 * held back while it waits for approval, and either
 * - came in as a request nobody has looked at yet (`triage_state` is
 *   `untriaged`), or
 * - sits in a workflow state of the `triage` category and nobody has marked
 *   it triaged, so a ticket moved there by hand still shows.
 */
import { TERMINAL_CATEGORIES, type WorkflowStateCategory } from '../../types/workflow'
import { matchesGroup } from './filter'
import type { CardData, FilterGroup } from './types'

/** The definition as a filter, which the Triage view uses as its predicate.
 * Held approvals are left to the list, which keeps them out of every view but
 * Awaiting approval. */
export const AWAITING_TRIAGE_PREDICATE: FilterGroup = {
  combinator: 'AND',
  children: [
    { field: 'workflow_state.category', op: 'not_in', value: [...TERMINAL_CATEGORIES] },
    {
      combinator: 'OR',
      children: [
        { field: 'triage_state', op: 'eq', value: 'untriaged' },
        // INTERIM(backfill of triage_state with sync events): the legacy
        // branch, for tickets that sat in a triage state before 1.1.12 (and
        // ones staff open there). The server marks every later move into a
        // triage state untriaged; once old rows carry the mark this branch
        // goes, here and in services/triage.rs. compat(app < 1.2.0)
        {
          combinator: 'AND',
          children: [
            { field: 'triage_state', op: 'is_empty', value: null },
            { field: 'workflow_state.category', op: 'eq', value: 'triage' },
          ],
        },
      ],
    },
  ],
}

/** What the definition reads of a ticket: a pool row or a card. */
export interface TriageFields {
  workflow_state: { category: WorkflowStateCategory } | null
  triage_state?: CardData['triage_state']
  approval_state?: CardData['approval_state']
}

export interface TriageContext {
  /** The workspace holds requests waiting for approval out of the queues. */
  approvalsHeld: boolean
}

/** Whether a request waiting for approval is held out of the queues.
 * INTERIM(heldForApproval.ts): replaced by the single definition in
 * `heldForApproval.ts` (stream A) when this branch rebases onto it. */
export function isHeldForApproval(ticket: TriageFields, ctx: TriageContext): boolean {
  return ctx.approvalsHeld && ticket.approval_state === 'pending'
}

/** Whether the ticket waits for triage. */
export function isAwaitingTriage(ticket: TriageFields, ctx: TriageContext): boolean {
  if (!ticket.workflow_state) return false
  if (isHeldForApproval(ticket, ctx)) return false
  return matchesGroup(AWAITING_TRIAGE_PREDICATE, ticket as unknown as CardData)
}

/** How many of `tickets` wait for triage. */
export function countAwaitingTriage(
  tickets: Iterable<TriageFields>,
  ctx: TriageContext,
): number {
  let n = 0
  for (const t of tickets) if (isAwaitingTriage(t, ctx)) n++
  return n
}
