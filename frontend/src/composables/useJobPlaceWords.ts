/**
 * Where each job on a list is, in the few words a row has room for: the
 * town, or the site's name when the job is at a site, and for the row that
 * wants them the street and the link that opens the maps app.
 *
 * Called once by the list, never by a row. A job at a site names the site
 * from the sync pool. A job at an unnamed address has only its ids in the
 * pool (a copied address can be someone's home, and purge can't reach sync
 * rows), so its town and street come from the map's jobs layer, one cached
 * read for every open job (`useJobPins`), which also carries the street of
 * a home that is a site.
 *
 * Staff only, and nothing while the Places area is off: then the map is
 * empty and the server is asked nothing. A job with no place has no entry,
 * unless the list asks for suggestions (My day): then it has the place its
 * card suggests, marked `suggested` for the row to say so.
 */
import { computed, inject, provide, toValue, type ComputedRef, type InjectionKey, type MaybeRefOrGetter } from 'vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import type { JobMapPin, SiteRow, TicketPlaceRow } from '@nosdesk/core/types/places'
import { mapsHrefOf } from '@/components/places/placeBrief'
import { useJobPins } from '@/composables/useJobPins'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useAuthStore } from '@/stores/auth'

export interface JobPlaceWords {
  /** The town, or the site's name for a job at a site. Null until an
   *  unnamed address has been read, or when it names no town. */
  town: string | null
  /** The street address, for the next job's own line. A home that is a
   *  site has none until the jobs layer has been read (its address never
   *  reaches the pool). */
  street: string | null
  /** Opens the maps app: coordinates for an exact pin, the address text
   *  for an approximate one. */
  maps: string | null
  /** Only suggested: nothing is saved, and the row says "Suggested". */
  suggested?: boolean
}

export type JobPlaces = ReadonlyMap<number, JobPlaceWords>

/** The words for each job, from what the pool holds and where the map's
 *  jobs layer says each one is. */
export function jobPlaceWords(
  ticketIds: readonly number[],
  ticketPlaces: readonly TicketPlaceRow[],
  sites: readonly SiteRow[],
  places: ReadonlyMap<number, JobMapPin>,
  suggested: ReadonlyMap<number, JobMapPin> = new Map(),
): Map<number, JobPlaceWords> {
  const wanted = new Set(ticketIds)
  const siteById = new Map(sites.map((s) => [s.id, s]))
  const words = new Map<number, JobPlaceWords>()
  for (const place of ticketPlaces) {
    if (!wanted.has(place.ticket_id)) continue
    const at = places.get(place.ticket_id)
    const site = place.site_id == null ? undefined : siteById.get(place.site_id)
    if (site) {
      // A site that has moved since the job's copy leaves the job at its
      // copy until someone chooses Update (A7): the jobs layer then draws it
      // by the copy (a key other than the site's), and the street and the
      // maps link follow the layer.
      if (at && at.key !== `site:${site.id}`) {
        words.set(place.ticket_id, { town: site.name, street: at.address ?? at.street, maps: mapsHrefOf(at, at.address) })
        continue
      }
      const street = site.address ?? at?.street ?? at?.address ?? null
      words.set(place.ticket_id, {
        town: site.name,
        street,
        maps: site.latitude != null || !at ? mapsHrefOf(site, street) : mapsHrefOf(at, street),
      })
      continue
    }
    // A site not in the pool (archived away, or not arrived yet) says nothing.
    if (place.site_id != null || !at) continue
    words.set(place.ticket_id, {
      town: at.city,
      street: at.street ?? at.address,
      maps: mapsHrefOf(at, at.address),
    })
  }
  for (const id of wanted) {
    const at = words.has(id) ? undefined : suggested.get(id)
    if (!at) continue
    const site = at.site_id == null ? undefined : siteById.get(at.site_id)
    words.set(id, {
      town: site?.name ?? at.city ?? at.street,
      street: at.street ?? at.address,
      maps: mapsHrefOf(at, at.address),
      suggested: true,
    })
  }
  return words
}

const EMPTY: JobPlaces = new Map()

export function useJobPlaceWords(
  ticketIds: MaybeRefOrGetter<readonly number[]>,
  { suggestions = false }: { suggestions?: boolean } = {},
): ComputedRef<JobPlaces> {
  const auth = useAuthStore()
  const { isOff } = useWorkspaceFeatures()
  const allowed = computed(() => auth.isTechnician && !isOff('places'))

  const ticketPlaces = useAggregate<TicketPlaceRow>('ticket_place')
  const sites = useAggregate<SiteRow>('site')

  const ids = computed(() => (allowed.value ? toValue(ticketIds) : []))
  /** Asked only when a job on the list has a place, or might be suggested one. */
  const asks = computed(() => {
    if (suggestions) return ids.value.length > 0
    const wanted = new Set(ids.value)
    return ticketPlaces.value.some((p) => wanted.has(p.ticket_id))
  })
  const { byTicket, suggestedByTicket } = useJobPins(asks, { suggestions: suggestions ? ids : undefined })

  return computed(() =>
    allowed.value && ids.value.length
      ? jobPlaceWords(ids.value, ticketPlaces.value, sites.value, byTicket.value, suggestedByTicket.value)
      : EMPTY,
  )
}

const JOB_PLACES: InjectionKey<ComputedRef<JobPlaces>> = Symbol('job-places')

/** For a view whose day lists sit several components down (the calendar). */
export function provideJobPlaces(places: ComputedRef<JobPlaces>): void {
  provide(JOB_PLACES, places)
}

export function injectJobPlaces(): ComputedRef<JobPlaces> {
  return inject(JOB_PLACES, computed(() => EMPTY))
}
