/**
 * Where every open job is, read once.
 *
 * The sync pool holds only the ids of a ticket's place: a copied address
 * can be someone's home, and purge can't reach a sync row (A16). So the
 * town, the street and the pin of each open job come from one REST read,
 * `GET /api/places/pins?layers=jobs`, which groups the jobs by place: a
 * site's jobs under the site, the jobs at one unnamed address under that
 * address. Places, My day and the calendar all read this one answer, kept
 * by Pinia Colada, and it is asked again when a ticket's place changes in
 * the pool.
 *
 * Staff only, and nothing while the Places area is off: then the server is
 * asked nothing and every map is empty.
 */
import { computed, toValue, watch, type ComputedRef, type MaybeRefOrGetter } from 'vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import type { JobMapPin, TicketPlaceRow } from '@nosdesk/core/types/places'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAuthStore } from '@/stores/auth'

export interface UseJobPins {
  /** The place each open job is at, by ticket. A job with no place, or one
   *  the answer hasn't caught up with, has no entry. */
  byTicket: ComputedRef<ReadonlyMap<number, JobMapPin>>
  /** Every place with an open job. */
  groups: ComputedRef<readonly JobMapPin[]>
}

/** The place of each ticket in `groups`. */
export function jobPinsByTicket(groups: readonly JobMapPin[]): Map<number, JobMapPin> {
  const map = new Map<number, JobMapPin>()
  for (const group of groups) for (const job of group.jobs) map.set(job.ticket_id, group)
  return map
}

/** `wanted` false asks the server nothing (a list with no placed job on it). */
export function useJobPins(wanted: MaybeRefOrGetter<boolean> = true): UseJobPins {
  const auth = useAuthStore()
  const { isOff } = useWorkspaceFeatures()
  const ticketPlaces = useAggregate<TicketPlaceRow>('ticket_place')
  const enabled = computed(() => auth.isTechnician && !isOff('places') && toValue(wanted))

  const query = useWorkspaceQuery({
    key: placesKeys.jobPins,
    query: async () => (await placesService.pins({ layers: ['jobs'] })).jobs,
    enabled: () => enabled.value && ticketPlaces.value.length > 0,
  })

  // A place set, changed or taken off, here or by anyone: read again.
  const stamp = computed(() => ticketPlaces.value.map((p) => `${p.ticket_id}:${p.updated_at}`).join(','))
  watch(stamp, (now, before) => {
    if (before !== undefined && now !== before && enabled.value) void query.refetch()
  })

  const groups = computed<readonly JobMapPin[]>(() =>
    enabled.value && Array.isArray(query.data.value) ? query.data.value : [],
  )
  return { groups, byTicket: computed(() => jobPinsByTicket(groups.value)) }
}
