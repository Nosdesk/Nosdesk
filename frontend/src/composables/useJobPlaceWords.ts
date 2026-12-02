/**
 * Where each job on a list is, in the few words a row has room for: the
 * town, or the site's name when the job is at a site, and for the row that
 * wants them the street and the link that opens the maps app.
 *
 * Called once by the list, never by a row. A job at a site reads from the
 * sync pool alone. A job at an unnamed address has only its ids in the pool
 * (a copied address can be someone's home, and purge can't reach sync
 * rows), so its town and street are read over REST, for a bounded number
 * of the jobs on screen, and cached.
 *
 * Staff only, and nothing while the Places area is off: then the map is
 * empty and the server is asked nothing. A job with no place has no entry.
 */
import { computed, inject, provide, toValue, type ComputedRef, type InjectionKey, type MaybeRefOrGetter } from 'vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { placesService } from '@nosdesk/core/services/placesService'
import type { SiteRow, TicketPlace, TicketPlaceRow } from '@nosdesk/core/types/places'
import { mapsHrefOf } from '@/components/places/placeBrief'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAuthStore } from '@/stores/auth'

export interface JobPlaceWords {
  /** The town, or the site's name for a job at a site. Null until an
   *  unnamed address has been read, or when it names no town. */
  town: string | null
  /** The street address, for the next job's own line. Null for a home
   *  that is a site (its address never reaches the pool). */
  street: string | null
  /** Opens the maps app: coordinates for an exact pin, the address text
   *  for an approximate one. */
  maps: string | null
}

export type JobPlaces = ReadonlyMap<number, JobPlaceWords>

/** The most unnamed addresses read for one list. */
export const JOB_PLACE_ADDRESSES_MAX = 40

/** The words for each job, from what the pool holds and what was read. */
export function jobPlaceWords(
  ticketIds: readonly number[],
  ticketPlaces: readonly TicketPlaceRow[],
  sites: readonly SiteRow[],
  copies: ReadonlyMap<number, TicketPlace>,
): Map<number, JobPlaceWords> {
  const wanted = new Set(ticketIds)
  const siteById = new Map(sites.map((s) => [s.id, s]))
  const words = new Map<number, JobPlaceWords>()
  for (const place of ticketPlaces) {
    if (!wanted.has(place.ticket_id)) continue
    const site = place.site_id == null ? undefined : siteById.get(place.site_id)
    if (site) {
      words.set(place.ticket_id, {
        town: site.name,
        street: site.address,
        maps: mapsHrefOf(site, site.address),
      })
      continue
    }
    // A site not in the pool (archived away, or not arrived yet) says nothing.
    if (place.site_id != null) continue
    const copy = copies.get(place.ticket_id)
    if (!copy) continue
    words.set(place.ticket_id, {
      town: copy.city,
      street: copy.street ?? copy.address,
      maps: mapsHrefOf(copy, copy.address),
    })
  }
  return words
}

/** The jobs whose address has to be read: at no site, lowest id first. */
export function unnamedJobIds(ticketIds: readonly number[], ticketPlaces: readonly TicketPlaceRow[]): number[] {
  const wanted = new Set(ticketIds)
  return ticketPlaces
    .filter((p) => p.site_id == null && wanted.has(p.ticket_id))
    .map((p) => p.ticket_id)
    .sort((a, b) => a - b)
    .slice(0, JOB_PLACE_ADDRESSES_MAX)
}

const EMPTY: JobPlaces = new Map()

export function useJobPlaceWords(ticketIds: MaybeRefOrGetter<readonly number[]>): ComputedRef<JobPlaces> {
  const auth = useAuthStore()
  const { isOff } = useWorkspaceFeatures()
  const allowed = computed(() => auth.isTechnician && !isOff('places'))

  const ticketPlaces = useAggregate<TicketPlaceRow>('ticket_place')
  const sites = useAggregate<SiteRow>('site')

  const ids = computed(() => (allowed.value ? toValue(ticketIds) : []))
  const unnamed = computed(() => unnamedJobIds(ids.value, ticketPlaces.value))

  const copiesQuery = useWorkspaceQuery({
    key: () => ['places', 'jobs', 'words', unnamed.value],
    query: async () => {
      const found = await Promise.all(unnamed.value.map((id) => placesService.getTicketPlace(id).catch(() => null)))
      return found.filter((p): p is TicketPlace => p !== null)
    },
    enabled: () => allowed.value && unnamed.value.length > 0,
  })
  const copies = computed(() => {
    const list = Array.isArray(copiesQuery.data.value) ? copiesQuery.data.value : []
    return new Map(list.map((p) => [p.ticket_id, p]))
  })

  return computed(() =>
    allowed.value && ids.value.length ? jobPlaceWords(ids.value, ticketPlaces.value, sites.value, copies.value) : EMPTY,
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
