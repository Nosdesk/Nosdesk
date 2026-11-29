/**
 * Held for approval: the one definition the ticket list, the Triage view and
 * the nav badge read.
 *
 * A workspace can hold requests back while they wait for approval
 * (`approval_waiting_display = 'held'`). A held request stays out of the
 * working queues until it is approved; the approval queue lists it, and so do
 * the views whose counts include it (`showsHeldRequests` in
 * `builtinViews.ts`). The server keeps the same rule in
 * `repository::ticket_approvals::holds_waiting_requests`.
 *
 * A leaf module: `triage.ts` reads it, and `builtinViews.ts` reads
 * `triage.ts`, so importing the views here would load one of them half
 * defined.
 */
import type { CardData } from './types'

export interface HeldContext {
  /** The workspace holds requests waiting for approval out of the queues. */
  approvalsHeld: boolean
}

/** Whether a request waiting for approval is held out of the queues. */
export function isHeldForApproval(
  ticket: Pick<CardData, 'approval_state'>,
  ctx: HeldContext,
): boolean {
  return ctx.approvalsHeld && ticket.approval_state === 'pending'
}
