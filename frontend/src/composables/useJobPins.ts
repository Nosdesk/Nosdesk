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
 * A job with no place may still have a suggested one, by the rule its
 * ticket's card uses. Those come apart from the rest, only to a caller that
 * asks, and say "Suggested" wherever they show: nothing is saved until
 * someone taps Use for this job.
 *
 * Staff only, and nothing while the Places area is off: then the server is
 * asked nothing and every map is empty.
 */
import { computed, onScopeDispose, toValue, watch, type ComputedRef, type MaybeRefOrGetter } from 'vue'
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
import { coarseStatusBucket } from '@nosdesk/core/types/workflow'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAuthStore } from '@/stores/auth'
import type { SyncTicket } from '@/sync/stores/tickets'

export interface UseJobPins {
  /** The place each open job is at, by ticket. A job with no place, or one
   *  the answer hasn't caught up with, has no entry. */
  byTicket: ComputedRef<ReadonlyMap<number, JobMapPin>>
  /** Where each open job with no place might be, by ticket. Empty unless
   *  asked for with `suggestions`. */
  suggestedByTicket: ComputedRef<ReadonlyMap<number, JobMapPin>>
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

export interface JobPinsOptions {
  /** Draws the sites too (Places): asks while there is a site as well, and
   *  again when a site or location changes. */
  withSites?: boolean
  /** Shows suggested places: asks with no job placed yet, and again when a
   *  job that might gain one arrives or changes hands. The ids of the jobs
   *  on the list, so no other job's change is a reason to ask; `true` for
   *  every open job (Places). */
  suggestions?: true | MaybeRefOrGetter<readonly number[]>
}

/** How long a job that arrived waits for others before the read. */
const SETTLE_MS = 1000

const NONE: ReadonlyMap<number, JobMapPin> = new Map()

const LAYERS = ['sites', 'locations', 'jobs', 'suggested'] as const

/**
 * `wanted` false asks the server nothing. A list of jobs asks only while a
 * ticket has a place, unless its options say otherwise.
 */
export function useJobPins(
  wanted: MaybeRefOrGetter<boolean> = true,
  { withSites = false, suggestions }: JobPinsOptions = {},
): UseJobPins {
  const auth = useAuthStore()
  const { isOff } = useWorkspaceFeatures()
  const ticketPlaces = useAggregate<TicketPlaceRow>('ticket_place')
  const poolSites = useAggregate<SiteRow>('site')
  const poolLocations = useAggregate<SiteLocationRow>('site_location')
  const tickets = useAggregate<SyncTicket>('ticket')
  const enabled = computed(() => auth.isTechnician && !isOff('places') && toValue(wanted))

  const query = useWorkspaceQuery({
    key: placesKeys.mapPins,
    query: () => placesService.pins({ layers: [...LAYERS] }),
    enabled: () =>
      enabled.value && (!!suggestions || ticketPlaces.value.length > 0 || (withSites && poolSites.value.length > 0)),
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

  // A job that might gain a suggestion, or whose requester or assignee has
  // changed: read again. One that closed or was placed needs no read.
  const placed = computed(() => new Set(ticketPlaces.value.map((p) => p.ticket_id)))
  const unplaced = computed(() => {
    const seen = new Set<string>()
    if (!suggestions || !enabled.value) return seen
    const listed = suggestions === true ? null : new Set(toValue(suggestions))
    for (const ticket of tickets.value) {
      if (listed && !listed.has(ticket.id)) continue
      if (!ticket.requester_uuid || placed.value.has(ticket.id)) continue
      const category = ticket.workflow_state?.category
      if (category && coarseStatusBucket(category) === 'closed') continue
      seen.add(`${ticket.id}:${ticket.requester_uuid}:${ticket.assignee_uuid ?? ''}`)
    }
    return seen
  })
  // A busy inbox brings several at once: they share one read.
  let asking: ReturnType<typeof setTimeout> | null = null
  watch(unplaced, (now, before) => {
    if (asking || !enabled.value || ![...now].some((job) => !before.has(job))) return
    asking = setTimeout(() => {
      asking = null
      if (enabled.value) void query.refetch()
    }, SETTLE_MS)
  })
  onScopeDispose(() => {
    if (asking) clearTimeout(asking)
  })

  const answer = computed(() => (enabled.value ? (query.data.value ?? null) : null))
  const groups = computed<readonly JobMapPin[]>(() => answer.value?.jobs ?? [])
  return {
    groups,
    byTicket: computed(() => jobPinsByTicket(groups.value)),
    suggestedByTicket: computed(() => {
      const found = suggestions ? answer.value?.suggested : undefined
      if (!found?.length) return NONE
      // A job placed since the answer has its own place.
      const map = jobPinsByTicket(found)
      for (const id of placed.value) map.delete(id)
      return map
    }),
    sites: computed(() => answer.value?.sites ?? []),
    locations: computed(() => answer.value?.locations ?? []),
  }
}
