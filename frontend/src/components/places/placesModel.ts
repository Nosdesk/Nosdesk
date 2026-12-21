/**
 * Places, as the screens read them: the tree of sites and the locations
 * inside them, the counts on each row, open jobs by day, and the pins the
 * map draws. Pure, so the views stay thin and this is what the specs test.
 *
 * Everything here comes from the sync pool (sites, locations, assets,
 * tickets and the ids of each ticket's place), so the tree paints at once.
 * What the pool leaves out (a town, a home's address and pin) is read over
 * REST and merged in by `SiteView`.
 */
import type { MapPin } from '@/components/location/types'
import type { PlacePrecision, SiteLocationRow, SiteRow } from '@nosdesk/core/types/places'
import { daysBetweenDays, type Day } from '@nosdesk/core/utils/ticketDates'

export type Translate = (key: string, args?: Record<string, string | number>) => string

/** A site from the pool, with what the REST list adds once it has loaded. */
export interface SiteView extends SiteRow {
  /** The town, for the row's second line. */
  city?: string | null
}

// ---- Keys -------------------------------------------------------------------

/** One id space for rows and pins, so a row and its pin select each other.
 *  A client is a level of the tree (and a scope for the map), and `own` is
 *  the group of the workspace's own sites, "Our places", once clients exist. */
export type PlaceKey = `site:${number}` | `loc:${number}` | `job:${number}` | `client:${number}` | 'own'

export const siteKey = (id: number): PlaceKey => `site:${id}`
export const locationKey = (id: number): PlaceKey => `loc:${id}`
export const jobKey = (ticketId: number): PlaceKey => `job:${ticketId}`
export const clientKey = (id: number): PlaceKey => `client:${id}`
export const OWN_KEY: PlaceKey = 'own'

export type PlaceKind = 'site' | 'loc' | 'job' | 'client'

/** A key's kind and id. `own` is a group, not a place, so it parses to
 *  null: choosing it opens or closes it. */
export function parseKey(key: string | null | undefined): { kind: PlaceKind; id: number } | null {
  if (!key) return null
  const [kind, raw] = key.split(':')
  const id = Number(raw)
  if (!Number.isInteger(id) || id <= 0) return null
  return kind === 'site' || kind === 'loc' || kind === 'job' || kind === 'client' ? { kind, id } : null
}

/** The live homes that don't say who lives there. */
export function homesToName<T extends SiteRow>(sites: readonly T[]): T[] {
  return sites.filter((s) => s.resident_missing && !s.archived_at)
}

// ---- Counts -----------------------------------------------------------------

export interface PlaceCount {
  assets: number
  tickets: number
}

export interface PlaceCounts {
  sites: Map<number, PlaceCount>
  /** Each location with everything inside it. */
  locations: Map<number, PlaceCount>
}

interface Placed {
  site_id?: number | null
  location_id?: number | null
}

function bump(map: Map<number, PlaceCount>, id: number, field: keyof PlaceCount): void {
  const count = map.get(id) ?? { assets: 0, tickets: 0 }
  count[field] += 1
  map.set(id, count)
}

/**
 * What is at each site and each location now: assets by where they are, and
 * open tickets by their place. A location's count includes the locations
 * inside it, so a closed branch still says what it holds.
 */
export function countPlaces(
  locations: readonly SiteLocationRow[],
  assets: readonly Placed[],
  ticketPlaces: readonly (Placed & { ticket_id: number })[],
  openTicketIds: ReadonlySet<number>,
): PlaceCounts {
  const parent = new Map(locations.map((l) => [l.id, l.parent_id]))
  const counts: PlaceCounts = { sites: new Map(), locations: new Map() }
  const add = (row: Placed, field: keyof PlaceCount) => {
    if (row.site_id == null) return
    bump(counts.sites, row.site_id, field)
    // Up through the location's ancestors; `seen` guards a broken chain.
    const seen = new Set<number>()
    let id = row.location_id ?? null
    while (id != null && !seen.has(id)) {
      seen.add(id)
      bump(counts.locations, id, field)
      id = parent.get(id) ?? null
    }
  }
  for (const asset of assets) add(asset, 'assets')
  for (const place of ticketPlaces) if (openTicketIds.has(place.ticket_id)) add(place, 'tickets')
  return counts
}

/** Counts in words; a zero is left out. */
export function countsText(count: PlaceCount | undefined, t: Translate, standins = 0): string {
  const parts: string[] = []
  if (count?.assets) parts.push(t('places-count-assets', { count: count.assets }))
  if (count?.tickets) parts.push(t('places-count-open-tickets', { count: count.tickets }))
  if (standins) parts.push(t('places-count-standins', { count: standins }))
  return parts.join(' · ')
}

// ---- The tree ---------------------------------------------------------------

export interface PlaceTreeRow {
  id: PlaceKey
  level: number
  name: string
  /** The second line: a town and the counts, or why there is no pin. */
  sub?: string
  /** A figure at the right edge. */
  aside?: string
  /** `true` open, `false` closed, absent for a leaf. */
  open?: boolean
  archived?: boolean
}

function byOrder(a: SiteLocationRow, b: SiteLocationRow): number {
  return a.sort_order - b.sort_order || a.name.localeCompare(b.name) || a.id - b.id
}

/** A site's locations by parent, each list in outline order. */
export function childrenByParent(locations: readonly SiteLocationRow[]): Map<number | null, SiteLocationRow[]> {
  const map = new Map<number | null, SiteLocationRow[]>()
  for (const l of locations) {
    const list = map.get(l.parent_id) ?? []
    list.push(l)
    map.set(l.parent_id, list)
  }
  for (const list of map.values()) list.sort(byOrder)
  return map
}

/** The town for a row. A home's address never reaches the pool, so until
 *  the REST list says where it is the row says only that it's a home. */
export function siteTown(site: SiteView, t: Translate): string {
  if (site.city) return site.city
  if (site.address) return site.address
  return site.residential ? t('places-site-home') : t('places-no-fixed-address')
}

function folded(text: string): string {
  return text.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase()
}

/** A client as the tree draws it: a level above its sites. */
export interface TreeClient {
  id: number
  name: string
  code?: string | null
  archived_at?: string | null
}

export interface SiteTreeOptions {
  /** Rows that are open, by key. */
  expanded: ReadonlySet<string>
  /** What Find holds. While set, every match shows, opened to it. */
  query?: string
  showArchived?: boolean
  /** The workspace's clients. With any, each is a level above its sites
   *  and the workspace's own sites sit under "Our places"; with none the
   *  sites are the top level. */
  clients?: readonly TreeClient[]
}

/** What a group of sites holds: how many sites, and the assets and open
 *  tickets at them. */
export function groupCountsText(siteIds: readonly number[], counts: PlaceCounts, t: Translate): string {
  if (siteIds.length === 0) return t('places-client-no-sites')
  const total: PlaceCount = { assets: 0, tickets: 0 }
  for (const id of siteIds) {
    const c = counts.sites.get(id)
    total.assets += c?.assets ?? 0
    total.tickets += c?.tickets ?? 0
  }
  return [t('places-count-sites', { count: siteIds.length }), countsText(total, t)].filter(Boolean).join(' · ')
}

/**
 * The Sites tree, flattened for rendering: each site, then its locations
 * while it is open. Typing in Find keeps the sites and locations whose name
 * matches, with the levels above each match so it keeps its path.
 *
 * Once the workspace has clients, each client is a level above its sites
 * (a client whose name matches keeps all its sites), and the workspace's
 * own sites sit under "Our places". With none, the sites are the top
 * level and the tree is as it always was.
 */
export function siteTreeRows(
  sites: readonly SiteView[],
  locations: readonly SiteLocationRow[],
  counts: PlaceCounts,
  t: Translate,
  options: SiteTreeOptions,
): PlaceTreeRow[] {
  const needle = folded(options.query?.trim() ?? '')
  const bySite = new Map<number, SiteLocationRow[]>()
  for (const l of locations) {
    if (l.archived_at) continue
    const list = bySite.get(l.site_id) ?? []
    list.push(l)
    bySite.set(l.site_id, list)
  }

  const shown = sites
    .filter((s) => options.showArchived || !s.archived_at)
    .slice()
    .sort((a, b) => a.name.localeCompare(b.name) || a.id - b.id)

  const clients = options.clients ?? []
  if (clients.length === 0) {
    const rows: PlaceTreeRow[] = []
    for (const site of shown) rows.push(...siteRows(site, bySite, counts, t, options, needle, 0))
    return rows
  }

  const rows: PlaceTreeRow[] = []
  const known = new Set(clients.map((c) => c.id))
  const group = (
    key: PlaceKey,
    name: string,
    members: SiteView[],
    extra: { archived?: boolean; matches: boolean; always: boolean },
  ) => {
    // A group whose own name matches shows every site of it, unfiltered.
    const inner = extra.matches ? '' : needle
    const children: PlaceTreeRow[] = []
    for (const site of members) children.push(...siteRows(site, bySite, counts, t, options, inner, 1))
    if (needle && !extra.matches && children.length === 0) return
    if (!needle && members.length === 0 && !extra.always) return
    const open = needle ? children.length > 0 : options.expanded.has(key)
    rows.push({
      id: key,
      level: 0,
      name,
      sub: groupCountsText(
        members.filter((s) => !s.archived_at).map((s) => s.id),
        counts,
        t,
      ),
      open: members.length > 0 ? open : undefined,
      archived: extra.archived,
    })
    if (open) rows.push(...children)
  }

  for (const client of [...clients].sort((a, b) => a.name.localeCompare(b.name) || a.id - b.id)) {
    const members = shown.filter((s) => s.client_id === client.id)
    if (client.archived_at && members.length === 0) continue
    const matches = !!needle && [client.name, client.code].some((v) => v && folded(v).includes(needle))
    group(clientKey(client.id), client.name, members, {
      archived: !!client.archived_at,
      matches,
      always: !client.archived_at,
    })
  }
  // The workspace's own, and any site whose client the viewer doesn't hold.
  const own = shown.filter((s) => s.client_id == null || !known.has(s.client_id))
  group(OWN_KEY, t('places-our-places'), own, {
    matches: !!needle && folded(t('places-our-places')).includes(needle),
    always: false,
  })
  return rows
}

/** One site's rows at `base`: the site, then its locations while it is
 *  open. Empty when Find holds something neither it nor a location inside
 *  it matches. */
function siteRows(
  site: SiteView,
  bySite: Map<number, SiteLocationRow[]>,
  counts: PlaceCounts,
  t: Translate,
  options: SiteTreeOptions,
  needle: string,
  base: number,
): PlaceTreeRow[] {
  const inside = bySite.get(site.id) ?? []
  const children = childrenByParent(inside)
  const siteMatches =
    !needle || [site.name, site.code, site.city, site.address].some((v) => v && folded(v).includes(needle))

  // With Find set: the locations that match, and every level above them.
  let keep: Set<number> | null = null
  if (needle) {
    keep = new Set()
    const byId = new Map(inside.map((l) => [l.id, l]))
    for (const l of inside) {
      if (!folded(l.name).includes(needle)) continue
      let at: SiteLocationRow | undefined = l
      while (at && !keep.has(at.id)) {
        keep.add(at.id)
        at = at.parent_id == null ? undefined : byId.get(at.parent_id)
      }
    }
    if (!siteMatches && keep.size === 0) return []
  }

  const rows: PlaceTreeRow[] = []
  const key = siteKey(site.id)
  const top = (children.get(null) ?? []).filter((l) => !keep || keep.has(l.id))
  const open = keep ? keep.size > 0 : options.expanded.has(key)
  const words = countsText(counts.sites.get(site.id), t)
  rows.push({
    id: key,
    level: base,
    name: site.name,
    sub: [siteTown(site, t), words].filter(Boolean).join(' · '),
    open: top.length > 0 ? open : undefined,
    archived: !!site.archived_at,
  })
  if (!open) return rows

  const walk = (list: SiteLocationRow[], level: number) => {
    for (const l of list) {
      if (keep && !keep.has(l.id)) continue
      const kids = (children.get(l.id) ?? []).filter((c) => !keep || keep.has(c.id))
      const lKey = locationKey(l.id)
      const lOpen = keep ? kids.length > 0 : options.expanded.has(lKey)
      const count = counts.locations.get(l.id)
      rows.push({
        id: lKey,
        level,
        name: l.name,
        aside: count?.assets ? String(count.assets) : undefined,
        open: kids.length > 0 ? lOpen : undefined,
      })
      if (lOpen) walk(kids, level + 1)
    }
  }
  walk(top, base + 1)
  return rows
}

/**
 * The Inside tree of one site (or of one location): every level open, with
 * the assets inside each at the right edge.
 */
export function insideRows(
  locations: readonly SiteLocationRow[],
  counts: PlaceCounts,
  rootId: number | null = null,
): PlaceTreeRow[] {
  const children = childrenByParent(locations.filter((l) => !l.archived_at))
  const rows: PlaceTreeRow[] = []
  const walk = (parentId: number | null, level: number) => {
    for (const l of children.get(parentId) ?? []) {
      const count = counts.locations.get(l.id)
      rows.push({
        id: locationKey(l.id),
        level,
        name: l.name,
        aside: count?.assets ? String(count.assets) : undefined,
      })
      walk(l.id, level + 1)
    }
  }
  walk(rootId, 0)
  return rows
}

/** A location and the levels above it, outermost first. */
export function locationPath(
  locationId: number | null | undefined,
  locations: readonly SiteLocationRow[],
): SiteLocationRow[] {
  const byId = new Map(locations.map((l) => [l.id, l]))
  const path: SiteLocationRow[] = []
  let at = locationId == null ? undefined : byId.get(locationId)
  while (at && !path.includes(at)) {
    path.unshift(at)
    at = at.parent_id == null ? undefined : byId.get(at.parent_id)
  }
  return path
}

/** A location and everything inside it, by id. */
export function withinLocation(locationId: number, locations: readonly SiteLocationRow[]): Set<number> {
  const children = childrenByParent(locations)
  const ids = new Set<number>()
  const walk = (id: number) => {
    if (ids.has(id)) return
    ids.add(id)
    for (const child of children.get(id) ?? []) walk(child.id)
  }
  walk(locationId)
  return ids
}

// ---- Arranging --------------------------------------------------------------

/** One write of an arrangement: a location and where it goes. */
export interface LocationMove {
  id: number
  parent_id?: number | null
  sort_order?: number
}

export type ArrangeAction = 'up' | 'down' | 'in' | 'out'

/** The most levels a site nests, as the server holds it. */
export const MAX_LOCATION_DEPTH = 8

/**
 * The writes that move a location one step: up or down among its siblings,
 * in under the sibling above it, or out beside its parent. Empty when the
 * step isn't possible (the first row can't go up, the top level can't go
 * out, the deepest level can't go in).
 */
export function arrangeLocation(
  locations: readonly SiteLocationRow[],
  id: number,
  action: ArrangeAction,
): LocationMove[] {
  const live = locations.filter((l) => !l.archived_at)
  const target = live.find((l) => l.id === id)
  if (!target) return []
  const children = childrenByParent(live)
  const siblings = children.get(target.parent_id) ?? []
  const index = siblings.findIndex((l) => l.id === id)

  if (action === 'up' || action === 'down') {
    const other = siblings[action === 'up' ? index - 1 : index + 1]
    if (!other) return []
    // Siblings may share a sort order (an import, an outline), so the two
    // swap places in a fresh numbering of the whole level.
    const order = siblings.map((l) => l.id)
    order[index] = other.id
    order[action === 'up' ? index - 1 : index + 1] = id
    return order
      .map((locId, i) => ({ id: locId, sort_order: i }))
      .filter((move, i) => siblings.find((l) => l.id === move.id)!.sort_order !== i)
  }

  if (action === 'in') {
    const above = siblings[index - 1]
    if (!above) return []
    const depthBelow = Math.max(0, ...[...withinLocation(id, live)].map((d) => live.find((l) => l.id === d)!.depth - target.depth))
    if (above.depth + 1 + depthBelow > MAX_LOCATION_DEPTH) return []
    const last = (children.get(above.id) ?? []).at(-1)
    return [{ id, parent_id: above.id, sort_order: last ? last.sort_order + 1 : 0 }]
  }

  // Out: beside its parent, straight after it.
  if (target.parent_id == null) return []
  const parent = live.find((l) => l.id === target.parent_id)
  if (!parent) return []
  const level = children.get(parent.parent_id) ?? []
  const order = level.map((l) => l.id)
  order.splice(order.indexOf(parent.id) + 1, 0, id)
  return order.map((locId, i) => {
    if (locId === id) return { id, parent_id: parent.parent_id, sort_order: i }
    return { id: locId, sort_order: i }
  }).filter((move) => move.id === id || level.find((l) => l.id === move.id)!.sort_order !== move.sort_order)
}

/** Names as an outline the server reads: one per line, two spaces a level. */
export function outlineText(items: readonly { name: string; depth: number }[]): string {
  return items
    .filter((item) => item.name.trim() !== '')
    .map((item) => `${'  '.repeat(Math.max(0, item.depth))}${item.name.trim()}`)
    .join('\n')
}

// ---- Jobs -------------------------------------------------------------------

/** An open ticket with a place. */
export interface JobView {
  ticketId: number
  number: number
  title: string
  /** The day it is planned for, if any. */
  day: Day | null
  /** `HH:MM`, when the day has a time. */
  time: string | null
  siteId: number | null
  locationId: number | null
  /** Where, in words: the place's name path, or a town once the address
   *  has loaded. Null for an address not read yet. */
  where: string | null
  /** The job has no place and this is the one its card suggests: the row
   *  says so, and the summary reads from here, since there is no brief. */
  suggested?: { name: string; address: string | null; maps: string | null }
}

export type JobDay = 'earlier' | 'today' | 'tomorrow' | 'later' | 'none'

export const JOB_DAYS: readonly JobDay[] = ['earlier', 'today', 'tomorrow', 'later', 'none']

export function jobDay(day: Day | null, today: Day): JobDay {
  if (!day) return 'none'
  const ahead = daysBetweenDays(today, day)
  if (ahead < 0) return 'earlier'
  if (ahead === 0) return 'today'
  return ahead === 1 ? 'tomorrow' : 'later'
}

/** Jobs by plan day, each day in time order; a day with no jobs is left out. */
export function groupJobs(
  jobs: readonly JobView[],
  today: Day,
  query = '',
): { day: JobDay; jobs: JobView[] }[] {
  const needle = folded(query.trim())
  const groups = new Map<JobDay, JobView[]>()
  for (const job of jobs) {
    if (needle && ![job.title, `#${job.number}`, job.where].some((v) => v && folded(v).includes(needle))) continue
    const key = jobDay(job.day, today)
    const list = groups.get(key) ?? []
    list.push(job)
    groups.set(key, list)
  }
  const order = (a: JobView, b: JobView) =>
    (a.day ?? '').localeCompare(b.day ?? '') ||
    (a.time ?? '99').localeCompare(b.time ?? '99') ||
    a.number - b.number
  return JOB_DAYS.filter((day) => groups.has(day)).map((day) => ({ day, jobs: groups.get(day)!.sort(order) }))
}

export function jobRow(job: JobView, t: Translate): PlaceTreeRow {
  const where = job.where ?? t('places-job-address')
  return {
    id: jobKey(job.ticketId),
    level: 0,
    name: job.title,
    sub: [`#${job.number}`, job.suggested ? t('job-place-suggested', { place: where }) : where].join(' · '),
    aside: job.time ?? undefined,
  }
}

// ---- Pins -------------------------------------------------------------------

interface Pinned {
  latitude: number | null
  longitude: number | null
  precision: PlacePrecision | null
  place_confirmed?: boolean | null
}

/** A place's pin for the map, or null with nowhere to draw it. A pin set by
 *  hand is exact; anything else keeps what the geocoder matched. */
export function pinOf(
  id: string,
  label: string,
  place: Pinned,
  address?: string | null,
  locality?: string | null,
): MapPin | null {
  if (place.latitude == null || place.longitude == null) return null
  const manual = place.precision === 'manual'
  return {
    id,
    label,
    lat: place.latitude,
    lon: place.longitude,
    precision: place.precision === 'manual' ? 'house' : place.precision,
    placeConfirmed: place.place_confirmed ?? null,
    source: manual ? 'manual' : null,
    address: address ?? null,
    locality: locality ?? null,
  }
}

/** The pins of the Sites tree: every site with one. With a site selected,
 *  the locations inside it that have a pin of their own show too. */
export function sitePins(
  sites: readonly SiteView[],
  locations: readonly SiteLocationRow[],
  selectedSiteId: number | null,
  showArchived = false,
): MapPin[] {
  const pins: MapPin[] = []
  for (const site of sites) {
    if (site.archived_at && !showArchived) continue
    const pin = pinOf(siteKey(site.id), site.name, site, site.address, site.city)
    if (pin) pins.push(pin)
  }
  if (selectedSiteId != null) {
    for (const l of locations) {
      if (l.site_id !== selectedSiteId || l.archived_at) continue
      // A location's own pin is always set by hand.
      const pin = pinOf(locationKey(l.id), l.name, { ...l, precision: 'manual' })
      if (pin) pins.push(pin)
    }
  }
  return pins
}
