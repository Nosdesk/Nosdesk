/**
 * The place picker's reasoning, kept pure so the specs test it and the
 * component stays a renderer.
 *
 * One picker serves a ticket's place, an asset's place, a move and a
 * stand-in. What it offers, in order: the requester's own group (where they
 * work, then their addresses), their client's sites (every site while the
 * workspace has no clients), the places this person picked recently, then
 * Find and a dropped pin. For a requester who belongs to a client, the
 * client's sites come first: their job is likelier at one of those than at
 * home. The likeliest answer is at the top and usually needs no typing.
 *
 * A ticket takes any place. An asset lives at a site (or a location inside
 * one), so there an address or a pin is named first, which makes it a site.
 */
import type { UserAddress } from '@nosdesk/core/services/userContactService'
import {
  candidateBody,
  candidateStreet,
  type LocationCandidate,
  type LocationSearchReason,
  type LocationSearchResult,
} from '@nosdesk/core/services/locationService'
import type { MoveAssetBody } from '@nosdesk/core/services/assetPlaceService'
import type { AddressPartsBody, SiteBody, TicketPlaceBody } from '@nosdesk/core/services/placesService'
import type { SiteLocationRow } from '@nosdesk/core/types/places'
import { childrenByParent, locationPath, type SiteView, type Translate } from '../placesModel'

// ---- What was chosen --------------------------------------------------------

/** A site, or a location inside it. */
export interface SiteChoice {
  kind: 'site'
  siteId: number
  /** Null for anywhere at the site. */
  locationId: number | null
  /** The name path, for the field that shows the choice. */
  label: string
}

/** One of a person's addresses, copied on the tap. */
export interface PersonAddressChoice {
  kind: 'person_address'
  addressId: number
  personUuid: string
  label: string
  address: UserAddress
}

/** An address the search found. */
export interface CandidateChoice {
  kind: 'candidate'
  candidate: LocationCandidate
  label: string
}

/** An address kept as typed: search is off, or found nothing. Also a
 *  job's own address when it is given a name, which then carries its
 *  parts and the pin it already had. */
export interface TypedChoice {
  kind: 'typed'
  /** The street line, or the whole address as typed. */
  text: string
  label: string
  parts?: AddressPartsBody
  residential?: boolean
  /** A pin set by hand for it. */
  pin?: { latitude: number; longitude: number }
}

/** A pin dropped by hand, which is exact. */
export interface PinChoice {
  kind: 'pin'
  latitude: number
  longitude: number
  label: string
}

export type PlaceChoice = SiteChoice | PersonAddressChoice | CandidateChoice | TypedChoice | PinChoice

/** What the host can store: any place (a ticket), only a site or a
 *  location inside one (an asset, a move, where a repair goes), or only an
 *  address or a pin (where a site being made is). */
export type PickerAccepts = 'any' | 'site' | 'address'

/** Whether `site` can be where a person whose client is `clientId` works:
 *  the server's rule (`work_sites::fits`). A home fits no one; a client's
 *  site fits that client's people and people with no client. */
export function fitsWorkSite(
  site: { client_id?: number | null; residential: boolean },
  clientId: number | null | undefined,
): boolean {
  if (site.residential) return false
  return site.client_id == null || clientId == null || site.client_id === clientId
}

/** Whether the picker lists the workspace's sites: not while it is asked
 *  for an address alone. */
export function offersSites(accepts: PickerAccepts): boolean {
  return accepts !== 'address'
}

/** Whether an address may be kept as typed, with no pin: anywhere but an
 *  asset's place, which has to be a site. */
export function keepsTyped(accepts: PickerAccepts): boolean {
  return accepts !== 'site'
}

/** Whether a choice needs a name before the host can take it: an asset's
 *  place is a site, so an address or a pin becomes one first. */
export function needsName(choice: PlaceChoice, accepts: PickerAccepts): boolean {
  return accepts === 'site' && choice.kind !== 'site'
}

/** A ticket's place from a choice, as `PUT /api/tickets/{id}/place` takes
 *  it. A candidate carries its town, postcode, region and country; the
 *  street goes beside it, since the server reads the street from `address`
 *  alone. */
export function ticketPlaceBody(choice: PlaceChoice): TicketPlaceBody {
  switch (choice.kind) {
    case 'site':
      return choice.locationId == null
        ? { site_id: choice.siteId }
        : { site_id: choice.siteId, location_id: choice.locationId }
    case 'person_address':
      return { address_id: choice.addressId }
    case 'candidate': {
      const street = candidateStreet(choice.candidate)
      return { address: street ? { street } : {}, candidate: candidateBody(choice.candidate) }
    }
    case 'typed':
      return {
        address: choice.parts ?? { street: choice.text },
        ...(choice.pin ? { pin: choice.pin } : {}),
        ...(choice.residential === undefined ? {} : { residential: choice.residential }),
      }
    case 'pin':
      return { pin: { latitude: choice.latitude, longitude: choice.longitude } }
  }
}

/** Where an asset goes, for a move, a bulk move and a transition's
 *  `move_to`. Null for anything but a site: name it first (`needsName`). */
export function moveTarget(choice: PlaceChoice): Pick<MoveAssetBody, 'site_id' | 'location_id'> | null {
  if (choice.kind !== 'site') return null
  return { site_id: choice.siteId, location_id: choice.locationId }
}

/** The site a named address or pin becomes. A pin has no address: the site
 *  is made, then its pin is set by hand (`pinAfter`). */
export function siteFromChoice(
  choice: Exclude<PlaceChoice, SiteChoice>,
  name: string,
): { body: SiteBody; pinAfter: { latitude: number; longitude: number } | null } {
  const trimmed = name.trim()
  switch (choice.kind) {
    case 'person_address': {
      const a = choice.address
      return {
        body: {
          name: trimmed,
          street: a.street,
          city: a.city,
          region: a.region,
          postal_code: a.postal_code,
          country: a.country,
          residential: a.address_type === 'home',
          origin_person_uuid: choice.personUuid,
        },
        pinAfter: null,
      }
    }
    case 'candidate': {
      const c = choice.candidate
      return {
        body: {
          name: trimmed,
          street: candidateStreet(c),
          city: c.locality || null,
          region: c.region || null,
          postal_code: c.postcode || null,
          country: c.country || null,
        },
        pinAfter: null,
      }
    }
    case 'typed':
      return {
        body: { name: trimmed, ...(choice.parts ?? { street: choice.text }), residential: choice.residential },
        pinAfter: choice.pin ?? null,
      }
    case 'pin':
      return { body: { name: trimmed }, pinAfter: { latitude: choice.latitude, longitude: choice.longitude } }
  }
}

// ---- Rows -------------------------------------------------------------------

/** One row of the picker: a place to choose, or an action said in words. */
export interface PickerRow {
  key: string
  name: string
  /** The second column on desktop, the second line on a phone. */
  detail?: string
  /** Indent, for a location inside a level. */
  level?: number
  chosen?: boolean
  /** An action (search addresses, drop a pin, name the job's address), in
   *  the accent colour. */
  action?: 'search' | 'pin' | 'typed' | 'name'
  choice?: PlaceChoice
}

export interface PickerGroup {
  key: string
  heading?: string
  rows: PickerRow[]
  /** A quiet line under the rows ("12 more. Type to find one."). */
  foot?: string
}

function folded(text: string): string {
  return text.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase()
}

/** A person's address on one line, without the country. */
export function addressLine(a: Pick<UserAddress, 'street' | 'city' | 'region' | 'postal_code'>): string {
  const tail = [a.city, a.region, a.postal_code].filter(Boolean).join(' ')
  return [a.street, tail].filter(Boolean).join(', ')
}

/** "Home", "Work" or the label someone gave the address. */
export function addressName(a: UserAddress, t: Translate): string {
  if (a.label?.trim()) return a.label.trim()
  return t(`place-picker-address-${a.address_type}`)
}

/** A site's second column: its town, else its address, else why it has
 *  neither. A home's address isn't in the pool, so it says only that. */
/** A client's name by id, once clients exist: the picker names each
 *  site's client, so two clients' "Head office" are told apart. */
export type ClientNameOf = (id: number | null | undefined) => string | null

function siteDetail(site: SiteView, t: Translate, clientName?: ClientNameOf): string {
  const where = site.address || site.city || (site.residential ? t('places-site-home') : t('places-no-fixed-address'))
  const client = clientName?.(site.client_id)
  return client ? `${client} · ${where}` : where
}

/** A location's path under its site, its client first when it has one. */
function pathDetail(site: SiteView, above: readonly { name: string }[], clientName?: ClientNameOf): string {
  const client = clientName?.(site.client_id)
  return [...(client ? [client] : []), site.name, ...above.map((l) => l.name)].join(' › ')
}

/** The name path of a site and a location inside it. */
export function placeLabel(
  site: Pick<SiteView, 'id' | 'name'>,
  locationId: number | null,
  locations: readonly SiteLocationRow[],
): string {
  return [site.name, ...locationPath(locationId, locations).map((l) => l.name)].join(' › ')
}

export function siteChoice(
  site: Pick<SiteView, 'id' | 'name'>,
  locationId: number | null,
  locations: readonly SiteLocationRow[],
): SiteChoice {
  return { kind: 'site', siteId: site.id, locationId, label: placeLabel(site, locationId, locations) }
}

/** A recently picked place: ids only, so nothing personal is kept on the
 *  device. */
export interface RecentPlace {
  siteId: number
  locationId: number | null
}

/** The most sites listed before typing; the rest are a few keys away. */
export const SUGGESTED_SITES_MAX = 6
export const RECENTS_MAX = 4

export interface SuggestionInput {
  accepts: PickerAccepts
  /** Whose addresses lead the list, on a ticket. */
  requester?: { uuid: string; name: string } | null
  addresses?: readonly UserAddress[]
  /** Where the requester works (their row's `work_site_id` and
   *  `work_location_id`): a "Works at" row leads their group, above their
   *  own addresses. */
  workSite?: { siteId: number; locationId: number | null } | null
  /** The requester's client, once clients exist: its sites follow the
   *  addresses under its name. Without one, the workspace's sites do.
   *  `leads` puts its sites above the addresses, for a requester who
   *  belongs to a client. */
  client?: { id?: number; name: string; siteIds: readonly number[]; leads?: boolean } | null
  /** Each site's client by name, once clients exist. */
  clientName?: ClientNameOf
  sites: readonly SiteView[]
  locations: readonly SiteLocationRow[]
  recents?: readonly RecentPlace[]
  /** The site the picker opened from (Move, from a site's page): its
   *  locations are two taps away, so it leads. */
  nearSiteId?: number | null
  /** A pin can be dropped: the map is on. */
  canPin: boolean
  /** The job's place is an unnamed address, which can be given a name. */
  nameable?: boolean
}

function liveSites(sites: readonly SiteView[]): SiteView[] {
  return sites.filter((s) => !s.archived_at).sort((a, b) => a.name.localeCompare(b.name) || a.id - b.id)
}

/**
 * "Works at  Acme › Head office": where the requester works, as a row of
 * their own group. Its name isn't "Work", so it can't be taken for an
 * address typed as Work. Choosing it links the site and location, as
 * choosing them anywhere in the picker does. Null for an archived site or
 * one the list doesn't hold; a location archived or gone leaves the site.
 */
function worksAtRow(input: SuggestionInput, byId: ReadonlyMap<number, SiteView>, t: Translate): PickerRow | null {
  const work = input.workSite
  const site = work ? byId.get(work.siteId) : undefined
  if (!work || !site) return null
  const path = locationPath(work.locationId, input.locations)
  const inside = path.length > 0 && path[0].site_id === site.id && path.every((l) => !l.archived_at) ? path : []
  const locationId = inside.length ? work.locationId : null
  return {
    key: `works-at:${site.id}:${locationId ?? 0}`,
    name: t('place-picker-works-at'),
    detail: pathDetail(site, inside, input.clientName),
    choice: siteChoice(site, locationId, input.locations),
  }
}

/**
 * What the picker shows before anything is typed. The requester's own group
 * (where they work, then their addresses), then their client's sites (or
 * the workspace's), then recents, then the pin; the client's sites first
 * when the client `leads`, unless the requester's group has where they
 * work, which then leads. A group with nothing in it isn't drawn.
 */
export function suggestionGroups(input: SuggestionInput, t: Translate): PickerGroup[] {
  const groups: PickerGroup[] = []
  const live = liveSites(input.sites)
  const byId = new Map(live.map((s) => [s.id, s]))
  let requesterGroup: PickerGroup | null = null
  let worksAt = false

  if (input.requester) {
    // Where they work leads; then their addresses, the primary first and
    // the rest as the person keeps them.
    const work = offersSites(input.accepts) ? worksAtRow(input, byId, t) : null
    const ordered = [...(input.addresses ?? [])].sort((a, b) => Number(b.is_primary) - Number(a.is_primary) || a.id - b.id)
    const addressRows = ordered
      .filter((a) => addressLine(a))
      .map<PickerRow>((a) => ({
        key: `address:${a.id}`,
        name: addressName(a, t),
        detail: addressLine(a),
        choice: {
          kind: 'person_address',
          addressId: a.id,
          personUuid: input.requester!.uuid,
          label: addressLine(a),
          address: a,
        },
      }))
    const rows = work ? [work, ...addressRows] : addressRows
    worksAt = !!work
    if (rows.length) {
      requesterGroup = { key: 'requester', heading: t('place-picker-for', { name: input.requester.name }), rows }
    }
  }
  // Where they work is the likeliest answer of all (the card suggests it
  // first), so a group that has it leads, above even their client's sites.
  const clientLeads = !!input.client?.leads && !worksAt
  if (requesterGroup && !clientLeads) groups.push(requesterGroup)

  const listed = new Set<number>()
  const siteRow = (site: SiteView, underClient = false): PickerRow => {
    listed.add(site.id)
    return {
      key: `site:${site.id}`,
      name: site.name,
      // Under its client's heading, the client goes without saying.
      detail: siteDetail(site, t, underClient ? undefined : input.clientName),
      choice: siteChoice(site, null, input.locations),
    }
  }

  const near = input.nearSiteId == null ? undefined : byId.get(input.nearSiteId)
  if (near) groups.push({ key: 'near', rows: [siteRow(near)] })

  if (input.client) {
    const rows = input.client.siteIds
      .map((id) => byId.get(id))
      .filter((s): s is SiteView => !!s && !listed.has(s.id))
      .map((s) => siteRow(s, true))
    if (rows.length) groups.push({ key: 'client', heading: input.client.name, rows })
    if (requesterGroup && clientLeads) groups.push(requesterGroup)
  } else {
    const rest = live.filter((s) => !listed.has(s.id))
    const rows = rest.slice(0, SUGGESTED_SITES_MAX).map((s) => siteRow(s))
    const more = rest.length - rows.length
    if (rows.length) {
      groups.push({
        key: 'sites',
        heading: t('place-picker-sites'),
        rows,
        foot: more > 0 ? t('place-picker-more-sites', { count: more }) : undefined,
      })
    }
  }

  const recentRows: PickerRow[] = []
  for (const recent of input.recents ?? []) {
    if (recentRows.length >= RECENTS_MAX) break
    const site = byId.get(recent.siteId)
    if (!site) continue
    // A site already listed above adds nothing; a location inside one does.
    if (recent.locationId == null && listed.has(site.id)) continue
    const path = locationPath(recent.locationId, input.locations)
    if (recent.locationId != null && (path.length === 0 || path[0].site_id !== site.id)) continue
    const leaf = path.at(-1)
    recentRows.push({
      key: `recent:${site.id}:${recent.locationId ?? 0}`,
      name: leaf ? leaf.name : site.name,
      detail: leaf ? pathDetail(site, path.slice(0, -1), input.clientName) : siteDetail(site, t, input.clientName),
      choice: siteChoice(site, recent.locationId, input.locations),
    })
  }
  if (recentRows.length) groups.push({ key: 'recent', heading: t('place-picker-recent'), rows: recentRows })

  const actions: PickerRow[] = []
  if (input.canPin) actions.push(pinRow(t))
  if (input.nameable) actions.push({ key: 'name', name: t('place-picker-name-this'), action: 'name' })
  if (actions.length) groups.push({ key: 'actions', rows: actions })
  return groups
}

export function pinRow(t: Translate): PickerRow {
  return { key: 'pin', name: t('place-picker-drop-pin'), action: 'pin' }
}

/** The most names Find lists; typing more narrows it. */
export const FIND_MAX = 8

export interface FindInput {
  query: string
  sites: readonly SiteView[]
  locations: readonly SiteLocationRow[]
  /** Address search is on for the workspace. */
  canSearch: boolean
  canPin: boolean
  /** The address may be kept as typed, with no pin (a ticket, with search
   *  off). */
  canType: boolean
  /** Each site's client by name, once clients exist: a client's name
   *  finds its sites too. */
  clientName?: ClientNameOf
}

/**
 * Find, as someone types: the sites and locations whose name matches, each
 * with its path, then the way on to an address search. Filtering names is a
 * filter over what the workspace already holds, not address suggestion: the
 * geocoder runs only when asked.
 */
export function findGroups(input: FindInput, t: Translate): PickerGroup[] {
  const query = input.query.trim()
  const needle = folded(query)
  if (!needle) return []
  const live = liveSites(input.sites)
  const byId = new Map(live.map((s) => [s.id, s]))

  const starts: PickerRow[] = []
  const contains: PickerRow[] = []
  const push = (name: string, row: PickerRow) => (folded(name).startsWith(needle) ? starts : contains).push(row)

  for (const site of live) {
    const hit = [site.name, site.code, input.clientName?.(site.client_id)].some((v) => v && folded(v).includes(needle))
    if (hit) {
      push(site.name, {
        key: `site:${site.id}`,
        name: site.name,
        detail: siteDetail(site, t, input.clientName),
        choice: siteChoice(site, null, input.locations),
      })
    }
  }
  for (const l of input.locations) {
    if (l.archived_at || !folded(l.name).includes(needle)) continue
    const site = byId.get(l.site_id)
    if (!site) continue
    const path = locationPath(l.id, input.locations)
    push(l.name, {
      key: `loc:${l.id}`,
      name: l.name,
      detail: pathDetail(site, path.slice(0, -1), input.clientName),
      choice: siteChoice(site, l.id, input.locations),
    })
  }

  const matches = [...starts, ...contains]
  const groups: PickerGroup[] = []
  if (matches.length) {
    const more = matches.length - FIND_MAX
    groups.push({
      key: 'matches',
      rows: matches.slice(0, FIND_MAX),
      foot: more > 0 ? t('place-picker-more-matches', { count: more }) : undefined,
    })
  }

  const actions: PickerRow[] = []
  if (input.canSearch) {
    actions.push({
      key: 'search',
      name: matches.length
        ? t('place-picker-search-addresses', { query })
        : t('place-picker-no-match-search', { query }),
      action: 'search',
    })
  } else if (input.canType && (matches.length === 0 || /\d/.test(query))) {
    // With search off, an address is kept as typed. A name that matched
    // something isn't an address unless it has a number in it.
    actions.push({ key: 'typed', name: t('place-picker-use-typed', { query }), action: 'typed', choice: typedChoice(query) })
  }
  if (actions.length) groups.push({ key: 'actions', rows: actions })
  else if (!matches.length) groups.push({ key: 'none', rows: [], foot: t('place-picker-no-match', { query }) })
  return groups
}

export function typedChoice(text: string): TypedChoice {
  const trimmed = text.trim()
  return { kind: 'typed', text: trimmed, label: trimmed }
}

// ---- Address search ---------------------------------------------------------

/** A candidate's precision in words, under its address. "Approximate" is
 *  never said without what it is approximate to. */
export function precisionWords(candidate: Pick<LocationCandidate, 'precision' | 'place_confirmed'>, t: Translate): string {
  if (candidate.precision === 'street') return t('place-picker-precision-street')
  if (candidate.precision === 'locality') return t('place-picker-precision-town')
  return candidate.place_confirmed ? t('place-picker-precision-house') : t('place-picker-precision-house-unconfirmed')
}

export function candidateRows(result: LocationSearchResult, t: Translate): PickerRow[] {
  return result.candidates.slice(0, 5).map((candidate, i) => ({
    key: `candidate:${i}`,
    name: candidate.label,
    detail: precisionWords(candidate, t),
    choice: { kind: 'candidate', candidate, label: candidate.label },
  }))
}

/** A country's name in the reader's language, else its code. */
export function countryName(code: string, locale?: string): string {
  try {
    return new Intl.DisplayNames(locale ? [locale] : undefined, { type: 'region' }).of(code.toUpperCase()) ?? code
  } catch {
    return code
  }
}

export interface DeclinedView {
  /** One sentence saying why there is nothing to choose. */
  message: string
  /** Countries to search instead, when the reason is about the country. */
  countries: string[]
}

/** Why a search found nothing, said plainly, and what to do instead. */
export function declinedView(
  result: LocationSearchResult,
  t: Translate,
  options: { canPin: boolean; locale?: string },
): DeclinedView {
  const reason: LocationSearchReason = result.reason ?? 'not_found'
  const pin = options.canPin ? 'pin' : 'plain'
  const others = result.countries.filter((c) => c.toUpperCase() !== (result.country ?? '').toUpperCase())
  switch (reason) {
    case 'postal_address':
      return { message: t('place-picker-declined-po-box'), countries: [] }
    case 'country_not_covered': {
      const country = result.country ? countryName(result.country, options.locale) : null
      return {
        message: country
          ? t(`place-picker-declined-country-${pin}`, { country })
          : t(`place-picker-declined-country-unnamed-${pin}`),
        countries: others,
      }
    }
    case 'country_needed':
    case 'unknown_country':
      return { message: t('place-picker-declined-country-needed'), countries: result.countries }
    // The search ran in one country, which may be one this device
    // remembered: the others stay a tap away, or an address elsewhere
    // could never be found from here.
    case 'unreadable':
      return { message: t('place-picker-declined-unreadable'), countries: others }
    case 'off':
      return { message: t('place-picker-declined-off'), countries: [] }
    default:
      return { message: t(`place-picker-declined-not-found-${pin}`), countries: others }
  }
}

// ---- Where at a site --------------------------------------------------------

/**
 * "Where at Head office?": anywhere at the site first, then its locations
 * in outline order, indented by level. Empty for a site with nothing
 * inside, which is chosen on the first tap.
 */
export function whereRows(
  site: Pick<SiteView, 'id' | 'name'>,
  locations: readonly SiteLocationRow[],
  chosenLocationId: number | null,
  t: Translate,
): PickerRow[] {
  const inside = locations.filter((l) => l.site_id === site.id && !l.archived_at)
  if (inside.length === 0) return []
  const children = childrenByParent(inside)
  const rows: PickerRow[] = [
    {
      key: 'anywhere',
      name: t('place-picker-anywhere', { site: site.name }),
      chosen: chosenLocationId == null,
      choice: siteChoice(site, null, locations),
    },
  ]
  const walk = (parentId: number | null, level: number) => {
    for (const l of children.get(parentId) ?? []) {
      rows.push({
        key: `loc:${l.id}`,
        name: l.name,
        level,
        chosen: chosenLocationId === l.id,
        choice: siteChoice(site, l.id, locations),
      })
      walk(l.id, level + 1)
    }
  }
  walk(null, 0)
  return rows
}

// ---- Where a dropped pin starts ---------------------------------------------

export interface PinStart {
  lat: number
  lon: number
  zoom: number
}

/** Where the map opens for a dropped pin: the place being corrected, else
 *  the requester's own pin, else among the workspace's sites. Null when
 *  nothing is known, and the map opens wide. */
export function pinStart(
  current: { latitude: number | null; longitude: number | null } | null | undefined,
  addresses: readonly { pin?: { latitude?: number; longitude?: number } | null }[] | undefined,
  sites: readonly SiteView[],
): PinStart | null {
  if (current?.latitude != null && current.longitude != null) {
    return { lat: current.latitude, lon: current.longitude, zoom: 17 }
  }
  for (const a of addresses ?? []) {
    if (a.pin?.latitude != null && a.pin.longitude != null) return { lat: a.pin.latitude, lon: a.pin.longitude, zoom: 16 }
  }
  const pinned = sites.filter((s) => !s.archived_at && s.latitude != null && s.longitude != null)
  if (pinned.length === 0) return null
  const lat = pinned.reduce((sum, s) => sum + s.latitude!, 0) / pinned.length
  const lon = pinned.reduce((sum, s) => sum + s.longitude!, 0) / pinned.length
  return { lat, lon, zoom: pinned.length === 1 ? 15 : 11 }
}
