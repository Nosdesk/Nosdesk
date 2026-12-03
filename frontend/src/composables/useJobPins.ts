/**
 * Where every open job is, read once.
 *
 * The sync pool holds only the ids of a ticket's place: a copied address
 * can be someone's home, and purge can't reach a sync row (A16). So the
 * town, the street and the pin of each open job come from one REST read,
 * `GET /api/places/pins`, which groups the jobs by place: a site's jobs
 * under the site, the jobs at one unnamed address under that address. The
 * same answer carries every pinned site and every location with a pin of
 * its own, a home's among them, which the pool leaves out for the same
 * reason. Places, My day and the calendar all read this one answer, kept
 * by Pinia Colada, and it is asked again when a place changes in the pool.
 *
 * Staff only, and nothing while the Places area is off: then the server is
 * asked nothing and every map is empty.
 */
import { computed, toValue, watch, type ComputedRef, type MaybeRefOrGetter } from 'vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import type {
  JobMapPin,
  LocationMapPin,
  SiteLocationRow,
  SiteMapPin,
  SiteRow,
  TicketPlaceRow,
} from '@nosdesk/core/types/places'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAuthStore } from '@/stores/auth'

export interface UseJobPins {
  /** The place each open job is at, by ticket. A job with no place, or one
   *  the answer hasn't caught up with, has no entry. */
  byTicket: ComputedRef<ReadonlyMap<number, JobMapPin>>
  /** Every place with an open job. */
  groups: ComputedRef<readonly JobMapPin[]>
  /** Every live site with a pin, a home's too. */
  sites: ComputedRef<readonly SiteMapPin[]>
  /** Every live location with a pin of its own. */
  locations: ComputedRef<readonly LocationMapPin[]>
}

/** The place of each ticket in `groups`. */
export function jobPinsByTicket(groups: readonly JobMapPin[]): Map<number, JobMapPin> {
  const map = new Map<number, JobMapPin>()
  for (const group of groups) for (const job of group.jobs) map.set(job.ticket_id, group)
  return map
}

const LAYERS = ['sites', 'locations', 'jobs'] as const

/**
 * `wanted` false asks the server nothing. A list of jobs asks only while a
 * ticket has a place; `withSites` (Places, which draws the sites too) asks
 * while there is a site as well, and again when a site or location changes.
 */
export function useJobPins(wanted: MaybeRefOrGetter<boolean> = true, withSites = false): UseJobPins {
  const auth = useAuthStore()
  const { isOff } = useWorkspaceFeatures()
  const ticketPlaces = useAggregate<TicketPlaceRow>('ticket_place')
  const poolSites = useAggregate<SiteRow>('site')
  const poolLocations = useAggregate<SiteLocationRow>('site_location')
  const enabled = computed(() => auth.isTechnician && !isOff('places') && toValue(wanted))

  const query = useWorkspaceQuery({
    key: placesKeys.mapPins,
    query: () => placesService.pins({ layers: [...LAYERS] }),
    enabled: () => enabled.value && (ticketPlaces.value.length > 0 || (withSites && poolSites.value.length > 0)),
  })

  // A place set, changed or taken off, here or by anyone: read again.
  const stamp = computed(() => {
    const jobs = ticketPlaces.value.map((p) => `${p.ticket_id}:${p.updated_at}`).join(',')
    if (!withSites) return jobs
    const sites = poolSites.value.map((p) => `${p.id}:${p.updated_at}`).join(',')
    const locations = poolLocations.value.map((p) => `${p.id}:${p.updated_at}`).join(',')
    return `${jobs}|${sites}|${locations}`
  })
  watch(stamp, (now, before) => {
    if (before !== undefined && now !== before && enabled.value) void query.refetch()
  })

  const answer = computed(() => (enabled.value ? (query.data.value ?? null) : null))
  const groups = computed<readonly JobMapPin[]>(() => answer.value?.jobs ?? [])
  return {
    groups,
    byTicket: computed(() => jobPinsByTicket(groups.value)),
    sites: computed(() => answer.value?.sites ?? []),
    locations: computed(() => answer.value?.locations ?? []),
  }
}
