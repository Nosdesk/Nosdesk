/**
 * Held for approval: the one definition the ticket list, the Triage view and
 * the nav badge read.
 *
 * A workspace can hold requests back while they wait for approval
 * (`approval_waiting_display = 'held'`). A held request stays out of the
 * working queues until it is approved; the approval queue lists it, and so do
 * the views whose counts include it. The server keeps the same rule in
 * `repository::ticket_approvals::holds_waiting_requests`.
 */
import { ALL_TICKETS_VIEW, AWAITING_APPROVAL_VIEW, isDashboardBuiltinViewId } from './builtinViews'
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

/**
 * Whether a view lists held requests: the approval queue does, as do All
 * Tickets (every ticket) and the dashboard drill-downs, whose KPIs count held
 * requests, so each list matches the number that led to it. Pass a saved
 * copy's built-in id, so the copy behaves as the built-in does.
 *
 * INTERIM(what a view includes, declared on the view in the 1.2 view catalogue)
 */
export function showsHeldRequests(viewId: string): boolean {
  return (
    viewId === AWAITING_APPROVAL_VIEW.id
    || viewId === ALL_TICKETS_VIEW.id
    || isDashboardBuiltinViewId(viewId)
  )
}
