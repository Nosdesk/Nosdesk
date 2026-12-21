/**
 * The workspace's places for the Places screens.
 *
 * Sites, locations, assets, tickets and the ids of each ticket's place come
 * from the sync pool, so the tree, the counts and the jobs paint from cache
 * and follow the live stream. The pool leaves out what purge must be able to
 * reach (a home's address and pin, a ticket's copied address), and a site's
 * town: those are read over REST, cached by Pinia Colada, and merged in.
 * The pins come from one read of `GET /api/places/pins` (`useJobPins`):
 * every pinned site and location, a home's too, and where the open jobs
 * are, with the jobs at one unnamed address grouped by its hash.
 */
import { computed, watch, type ComputedRef } from 'vue'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { placesService } from '@nosdesk/core/services/placesService'
import type { JobMapPin, Site, SiteLocationRow, SiteRow, TicketPlaceRow } from '@nosdesk/core/types/places'
import { coarseStatusBucket } from '@nosdesk/core/types/workflow'
import { planDay } from '@nosdesk/core/utils/ticketDates'
import type { SyncTicket } from '@/sync/stores/tickets'
import type { MapPin } from '@/components/location/types'
import { useJobPins } from '@/composables/useJobPins'
import {
  countPlaces,
  jobKey,
  locationPath,
  pinOf,
  siteKey,
  type JobView,
  type PlaceCounts,
  type SiteView,
} from '@/components/places/placesModel'
import { mapsHrefOf } from '@/components/places/placeBrief'

/** An asset as the pool holds it, as far as Places reads it. */
export interface PlaceAsset {
  id: number
  name: string
  asset_tag?: string | null
  status?: string | null
  site_id?: number | null
  location_id?: number | null
  /** The location typed in words, kept as a note once the asset is placed. */
  location?: string | null
}

/** Every site over REST, for what the pool leaves out. */
export const PLACES_SITE_LIST_KEY = ['places', 'sites', 'list'] as const
const SITE_PAGE = 200
/** A workspace past this many sites keeps the pool's rows for the rest. */
const SITE_PAGES_MAX = 10

async function loadSites(): Promise<Site[]> {
  const sites: Site[] = []
  let cursor: string | undefined
  for (let page = 0; page < SITE_PAGES_MAX; page++) {
    const result = await placesService.listSites({ include_archived: true, limit: SITE_PAGE, cursor })
    sites.push(...result.sites)
    if (!result.next_cursor) break
    cursor = result.next_cursor
  }
  return sites
}

function isOpen(ticket: SyncTicket): boolean {
  const category = ticket.workflow_state?.category
  return !category || coarseStatusBucket(category) !== 'closed'
}

export interface UsePlaces {
  sites: ComputedRef<SiteView[]>
  locations: ComputedRef<SiteLocationRow[]>
  assets: ComputedRef<PlaceAsset[]>
  counts: ComputedRef<PlaceCounts>
  /** Open tickets with a place, or one suggested for them, in no order. */
  jobs: ComputedRef<JobView[]>
  /** One pin for each place that has an open job and somewhere to draw it.
   *  Jobs at one site (or one address) share its pin: pins at the same
   *  point would only ever stack, and none could be chosen. */
  jobPins: ComputedRef<MapPin[]>
  /** The pin each job is drawn by, by ticket id. */
  jobPinIds: ComputedRef<Map<number, string>>
  /** Open tickets by id, for the lists on a place's page. */
  openTickets: ComputedRef<Map<number, SyncTicket>>
  ticketPlaces: ComputedRef<TicketPlaceRow[]>
  /** Archived sites, counted for the filter. */
  archivedCount: ComputedRef<number>
}

/** `enabled` false (the Places area turned off) asks the server nothing. */
export function usePlaces(enabled: () => boolean = () => true): UsePlaces {
  const poolSites = useAggregate<SiteRow>('site')
  const poolLocations = useAggregate<SiteLocationRow>('site_location')
  const assets = useAggregate<PlaceAsset>('asset')
  const tickets = useAggregate<SyncTicket>('ticket')
  const ticketPlaces = useAggregate<TicketPlaceRow>('ticket_place')

  const listQuery = useWorkspaceQuery({ key: PLACES_SITE_LIST_KEY, query: loadSites, enabled })
  const details = computed(() => {
    const list = Array.isArray(listQuery.data.value) ? listQuery.data.value : []
    return new Map(list.map((s) => [s.id, s]))
  })
  // A site changed in the pool: its town or a home's pin may have too.
  const stamp = computed(() => poolSites.value.map((s) => `${s.id}:${s.updated_at}`).join(','))
  watch(stamp, (now, before) => {
    if (before !== undefined && now !== before && enabled()) void listQuery.refetch()
  })

  // What the maps draw, in one read: where each open job is, and the pins
  // the pool never carries (a home's, and a location's inside a home).
  const {
    byTicket: jobPlaces,
    suggestedByTicket,
    sites: sitePinRows,
    locations: locationPinRows,
  } = useJobPins(enabled, { withSites: true, suggestions: true })
  const sitePinById = computed(() => new Map(sitePinRows.value.map((p) => [p.id, p])))
  const locationPinById = computed(() => new Map(locationPinRows.value.map((p) => [p.id, p])))

  const sites = computed<SiteView[]>(() =>
    poolSites.value.map((row) => {
      const detail = details.value.get(row.id)
      const pin = sitePinById.value.get(row.id)
      if (!detail && !pin) return row
      return {
        ...row,
        city: detail?.city ?? pin?.city,
        address: row.address ?? detail?.address ?? pin?.address ?? null,
        latitude: row.latitude ?? pin?.latitude ?? detail?.latitude ?? null,
        longitude: row.longitude ?? pin?.longitude ?? detail?.longitude ?? null,
      }
    }),
  )
  const locations = computed<SiteLocationRow[]>(() =>
    poolLocations.value.map((row) => {
      const pin = row.latitude == null ? locationPinById.value.get(row.id) : undefined
      return pin ? { ...row, latitude: pin.latitude, longitude: pin.longitude } : row
    }),
  )

  const openTickets = computed(() => new Map(tickets.value.filter(isOpen).map((t) => [t.id, t])))
  const counts = computed(() =>
    countPlaces(locations.value, assets.value, ticketPlaces.value, new Set(openTickets.value.keys())),
  )

  const openPlaces = computed(() => ticketPlaces.value.filter((p) => openTickets.value.has(p.ticket_id)))

  const siteById = computed(() => new Map(sites.value.map((s) => [s.id, s])))

  /** Open jobs with a suggested place and no place. The counts leave them out. */
  const suggestions = computed(() =>
    [...suggestedByTicket.value]
      .filter(([id]) => openTickets.value.has(id))
      .sort(([a], [b]) => a - b)
      .map(([id, at]) => ({ ticket: openTickets.value.get(id)!, at })),
  )
  function pathOf(site: SiteView, locationId: number | null): string {
    return [site.name, ...locationPath(locationId, locations.value).map((l) => l.name)].join(' › ')
  }
  function jobOf(ticket: SyncTicket): Pick<JobView, 'ticketId' | 'number' | 'title' | 'day' | 'time'> {
    return {
      ticketId: ticket.id,
      number: ticket.number,
      title: ticket.title,
      day: planDay(ticket),
      time: (ticket.start_time ?? ticket.due_time ?? null)?.slice(0, 5) ?? null,
    }
  }
  function suggestedJob(ticket: SyncTicket, at: JobMapPin): JobView {
    const site = at.site_id == null ? undefined : siteById.value.get(at.site_id)
    const locationId = at.jobs.find((j) => j.ticket_id === ticket.id)?.location_id ?? null
    const path = site ? pathOf(site, locationId) : null
    return {
      ...jobOf(ticket),
      siteId: at.site_id,
      locationId,
      where: path ?? at.city ?? at.address,
      suggested: {
        name: path ?? at.address ?? at.city ?? ticket.title,
        address: path ? at.address : null,
        maps: mapsHrefOf(at, at.address),
      },
    }
  }

  const jobs = computed<JobView[]>(() => [
    ...openPlaces.value.map((place): JobView => {
      const ticket = openTickets.value.get(place.ticket_id)!
      const site = place.site_id == null ? undefined : siteById.value.get(place.site_id)
      const at = jobPlaces.value.get(place.ticket_id)
      const where = site
        ? pathOf(site, place.location_id)
        : (at?.city ?? at?.address ?? null)
      return {
        ...jobOf(ticket),
        siteId: place.site_id,
        locationId: place.location_id,
        where,
      }
    }),
    ...suggestions.value.map(({ ticket, at }) => suggestedJob(ticket, at)),
  ])

  const jobMap = computed(() => {
    const pins = new Map<string, MapPin>()
    const ids = new Map<number, string>()
    // A site's jobs share the site's pin. Jobs at one unnamed address share
    // one pin too: the server groups them by the address's hash, so two
    // spellings of one address are one place.
    const byPlace = new Map<string, string>()
    for (const place of [...openPlaces.value].sort((a, b) => a.ticket_id - b.ticket_id)) {
      const ticket = openTickets.value.get(place.ticket_id)!
      const site = place.site_id == null ? undefined : siteById.value.get(place.site_id)
      const at = jobPlaces.value.get(place.ticket_id)
      // A job whose site has moved since its copy stands at the copy until
      // someone chooses Update (A7); the jobs layer keys it by the copy.
      if (site && !(at && at.key !== siteKey(site.id))) {
        const pin = pinOf(siteKey(site.id), site.name, site, site.address, site.city)
        if (!pin) continue
        pins.set(pin.id, pin)
        ids.set(ticket.id, pin.id)
        continue
      }
      if (!at) continue
      const shared = byPlace.get(at.key)
      if (shared) {
        ids.set(ticket.id, shared)
        continue
      }
      const pin = pinOf(jobKey(ticket.id), at.address ?? ticket.title, at, at.address, at.city)
      if (!pin) continue
      byPlace.set(at.key, pin.id)
      pins.set(pin.id, pin)
      ids.set(ticket.id, pin.id)
    }
    // A suggested job shares the pin already at its place; else it has one
    // that says it is a suggestion.
    for (const { ticket, at } of suggestions.value) {
      const shared = byPlace.get(at.key) ?? (pins.has(at.key) ? at.key : undefined)
      if (shared) {
        ids.set(ticket.id, shared)
        continue
      }
      const site = at.site_id == null ? undefined : siteById.value.get(at.site_id)
      const pin = site
        ? pinOf(siteKey(site.id), site.name, site, site.address, site.city)
        : pinOf(jobKey(ticket.id), at.address ?? ticket.title, at, at.address, at.city)
      if (!pin) continue
      byPlace.set(at.key, pin.id)
      pins.set(pin.id, { ...pin, suggested: true })
      ids.set(ticket.id, pin.id)
    }
    return { pins: [...pins.values()], ids }
  })

  return {
    sites,
    locations,
    assets,
    counts,
    jobs,
    jobPins: computed(() => jobMap.value.pins),
    jobPinIds: computed(() => jobMap.value.ids),
    openTickets,
    ticketPlaces,
    archivedCount: computed(() => poolSites.value.filter((s) => s.archived_at).length),
  }
}
