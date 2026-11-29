/**
 * How many tickets wait for triage, from the client pool, by the shared
 * definition (`@nosdesk/core/sync/views/triage`). Zero for anyone who doesn't
 * handle tickets: the count is a call to the team.
 */
import { computed, type ComputedRef } from 'vue'
import { countAwaitingTriage } from '@nosdesk/core/sync/views/triage'
import { useAuthStore } from '@/stores/auth'
import { useSyncTicketsStore } from '@/sync/stores/tickets'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'
import { ticketListLink } from '@/utils/ticketListLink'

/** Where the count leads: the Triage view, by the list's one link builder. */
export const TRIAGE_VIEW_PATH = ticketListLink({ view: 'triage' })

export function useTriageCount(): ComputedRef<number> {
  const auth = useAuthStore()
  const tickets = useSyncTicketsStore().all()
  const { approvalsHeld } = useWorkspaceCapabilities()
  return computed(() =>
    auth.isTechnician
      ? countAwaitingTriage(tickets.value, { approvalsHeld: approvalsHeld.value })
      : 0,
  )
}
