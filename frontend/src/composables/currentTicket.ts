/**
 * The ticket a page is about, for anything rendered inside it.
 *
 * The ticket page provides it once. What needs it sits several layers down
 * in shared components (the `#` picker inside an editor inside a composer)
 * that otherwise know nothing of tickets, so passing it as a prop would mean
 * every editor carrying a ticket id for one child, and a new editor on the
 * page forgetting to.
 */
import { computed, inject, provide, toValue, type ComputedRef, type InjectionKey, type MaybeRefOrGetter } from 'vue'

const CURRENT_TICKET: InjectionKey<ComputedRef<number | null>> = Symbol('nosdesk:current-ticket')

export function provideCurrentTicketId(id: MaybeRefOrGetter<number | null | undefined>): void {
  provide(CURRENT_TICKET, computed(() => toValue(id) ?? null))
}

/** The id of the ticket this is rendered in; null anywhere else. */
export function useCurrentTicketId(): ComputedRef<number | null> {
  return inject(CURRENT_TICKET, () => computed(() => null), true)
}
