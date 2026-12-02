/**
 * The workspace's places for the Places screens.
 *
 * Sites, locations, assets, tickets and the ids of each ticket's place come
 * from the sync pool, so the tree, the counts and the jobs paint from cache
 * and follow the live stream. The pool leaves out what purge must be able to
 * reach (a home's address and pin, a ticket's copied address), and a site's
 * town: those are read over REST, cached by Pinia Colada, and merged in.
 */
import { computed, watch, type ComputedRef } from 'vue'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { placesService } from '@nosdesk/core/services/placesService'
import type {
  Site,
  SiteLocationRow,
  SiteRow,
  TicketPlace,
  TicketPlaceRow,
} from '@nosdesk/core/types/places'
import { coarseStatusBucket } from '@nosdesk/core/types/workflow'
import { planDay } from '@nosdesk/core/utils/ticketDates'
import type { SyncTicket } from '@/sync/stores/tickets'
import type { MapPin } from '@/components/location/types'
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

/** An asset as the pool holds it, as far as Places reads it. */
export interface PlaceAsset {
  id: number
  name: string
  asset_tag?: string | null
  status?: string | null
  site_id?: number | null
  location_id?: number | null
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

/** The most jobs at an unnamed address whose address is read for the list. */
const JOB_ADDRESSES_MAX = 60

function isOpen(ticket: SyncTicket): boolean {
  const category = ticket.workflow_state?.category
  return !category || coarseStatusBucket(category) !== 'closed'
}

export interface UsePlaces {
  sites: ComputedRef<SiteView[]>
  locations: ComputedRef<SiteLocationRow[]>
  assets: ComputedRef<PlaceAsset[]>
  counts: ComputedRef<PlaceCounts>
  /** Open tickets with a place, in no order. */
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
  const locations = useAggregate<SiteLocationRow>('site_location')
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

  const sites = computed<SiteView[]>(() =>
    poolSites.value.map((row) => {
      const detail = details.value.get(row.id)
      if (!detail) return row
      return {
        ...row,
        city: detail.city,
        address: row.address ?? detail.address,
        latitude: row.latitude ?? detail.latitude,
        longitude: row.longitude ?? detail.longitude,
      }
    }),
  )

  const openTickets = computed(() => new Map(tickets.value.filter(isOpen).map((t) => [t.id, t])))
  const counts = computed(() =>
    countPlaces(locations.value, assets.value, ticketPlaces.value, new Set(openTickets.value.keys())),
  )

  const openPlaces = computed(() => ticketPlaces.value.filter((p) => openTickets.value.has(p.ticket_id)))

  // A job at an unnamed address: the pool has its ids only (A16), so the
  // copied address and pin are read per job, for a bounded number of them.
  const unnamedIds = computed(() =>
    openPlaces.value
      .filter((p) => p.site_id == null)
      .map((p) => p.ticket_id)
      .sort((a, b) => a - b)
      .slice(0, JOB_ADDRESSES_MAX),
  )
  const addressQuery = useWorkspaceQuery({
    key: () => ['places', 'jobs', 'addresses', unnamedIds.value],
    query: async () => {
      const found = await Promise.all(
        unnamedIds.value.map((id) => placesService.getTicketPlace(id).catch(() => null)),
      )
      return found.filter((p): p is TicketPlace => p !== null)
    },
    enabled: () => enabled() && unnamedIds.value.length > 0,
  })
  const addresses = computed(() => {
    const list = Array.isArray(addressQuery.data.value) ? addressQuery.data.value : []
    return new Map(list.map((p) => [p.ticket_id, p]))
  })

  const siteById = computed(() => new Map(sites.value.map((s) => [s.id, s])))

  const jobs = computed<JobView[]>(() =>
    openPlaces.value.map((place) => {
      const ticket = openTickets.value.get(place.ticket_id)!
      const site = place.site_id == null ? undefined : siteById.value.get(place.site_id)
      const copy = addresses.value.get(place.ticket_id)
      const where = site
        ? [site.name, ...locationPath(place.location_id, locations.value).map((l) => l.name)].join(' › ')
        : (copy?.city ?? copy?.address ?? null)
      return {
        ticketId: ticket.id,
        number: ticket.number,
        title: ticket.title,
        day: planDay(ticket),
        time: (ticket.start_time ?? ticket.due_time ?? null)?.slice(0, 5) ?? null,
        siteId: place.site_id,
        locationId: place.location_id,
        where,
      }
    }),
  )

  const jobMap = computed(() => {
    const pins = new Map<string, MapPin>()
    const ids = new Map<number, string>()
    // A site's jobs share the site's pin. Jobs at one unnamed address share
    // the pin of the first of them, found by where it is.
    const byPoint = new Map<string, string>()
    for (const place of [...openPlaces.value].sort((a, b) => a.ticket_id - b.ticket_id)) {
      const ticket = openTickets.value.get(place.ticket_id)!
      const site = place.site_id == null ? undefined : siteById.value.get(place.site_id)
      if (site) {
        const pin = pinOf(siteKey(site.id), site.name, site, site.address, site.city)
        if (!pin) continue
        pins.set(pin.id, pin)
        ids.set(ticket.id, pin.id)
        continue
      }
      const copy = addresses.value.get(place.ticket_id)
      const pin = copy ? pinOf(jobKey(ticket.id), copy.address ?? ticket.title, copy, copy.address, copy.city) : null
      if (!pin) continue
      const point = `${pin.lat},${pin.lon}`
      const shared = byPoint.get(point)
      if (shared) ids.set(ticket.id, shared)
      else {
        byPoint.set(point, pin.id)
        pins.set(pin.id, pin)
        ids.set(ticket.id, pin.id)
      }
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
