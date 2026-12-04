import { describe, expect, it } from 'vitest'
import type { LocationCandidate, LocationSearchResult } from '@nosdesk/core/services/locationService'
import { candidateStreet } from '@nosdesk/core/services/locationService'
import type { UserAddress } from '@nosdesk/core/services/userContactService'
import type { SiteLocationRow } from '@nosdesk/core/types/places'
import type { SiteView, Translate } from '../../placesModel'
import {
  candidateRows,
  declinedView,
  findGroups,
  moveTarget,
  needsName,
  pinStart,
  precisionWords,
  siteFromChoice,
  suggestionGroups,
  ticketPlaceBody,
  whereRows,
  type PlaceChoice,
  fitsWorkSite,
} from '../pickerModel'

// Keys stand in for their words, with their arguments beside them.
const t: Translate = (key, args) => (args ? `${key}(${Object.values(args).join(',')})` : key)

function site(id: number, name: string, extra: Partial<SiteView> = {}): SiteView {
  return {
    id, name, code: null, kind: null, status: 'active', residential: false, time_zone: null, has_pin: true,
    precision: 'house', place_confirmed: true, address: `${id} Moray St, Southbank`, latitude: -37.8, longitude: 144.9,
    archived_at: null, updated_at: '2026-12-01T00:00:00Z', ...extra,
  }
}
function loc(id: number, siteId: number, parent: number | null, name: string, order = id): SiteLocationRow {
  return { id, site_id: siteId, parent_id: parent, name, kind: null, depth: parent ? 2 : 1, sort_order: order, latitude: null, longitude: null, archived_at: null, updated_at: '' }
}
function address(id: number, extra: Partial<UserAddress> = {}): UserAddress {
  return { id, user_uuid: 'u1', address_type: 'home', is_primary: false, street: '27 Earl St', city: 'Windsor', region: 'VIC', postal_code: '3181', country: 'AU', source: null, label: null, ...extra }
}
const candidate = (extra: Partial<LocationCandidate> = {}): LocationCandidate => ({
  label: '3/12 Raleigh St, Windsor VIC 3181', precision: 'house', position: { lat: -37.85, lon: 144.99 }, place_confirmed: true,
  approximate: false, source: 'G-NAF', locality: 'Windsor', postcode: '3181', region: 'VIC', country: 'AU', ...extra,
})
const SITES = [site(1, 'Head office'), site(2, 'Workshop'), site(3, 'Old depot', { archived_at: 'x' })]
const LOCS = [loc(10, 1, null, 'Level 1'), loc(13, 10 && 1, 10, 'Studio B'), loc(14, 1, null, 'Level 2')]
const keys = (groups: { key: string }[]) => groups.map((g) => g.key)

describe('suggestions', () => {
  const base = { accepts: 'any' as const, sites: SITES, locations: LOCS, canPin: true }

  it("leads with the requester's addresses, primary first, then sites, recents and the pin", () => {
    const groups = suggestionGroups(
      { ...base, requester: { uuid: 'u1', name: 'Priya Raman' }, addresses: [address(1, { address_type: 'work' }), address(2, { is_primary: true })], recents: [{ siteId: 1, locationId: 13 }] },
      t,
    )
    expect(keys(groups)).toEqual(['requester', 'sites', 'recent', 'actions'])
    expect(groups[0].heading).toBe('place-picker-for(Priya Raman)')
    expect(groups[0].rows.map((r) => r.name)).toEqual(['place-picker-address-home', 'place-picker-address-work'])
    expect(groups[0].rows[0].choice).toMatchObject({ kind: 'person_address', addressId: 2, personUuid: 'u1' })
    expect(groups[1].rows.map((r) => r.name)).toEqual(['Head office', 'Workshop'])
    expect(groups[2].rows[0]).toMatchObject({ name: 'Studio B', detail: 'Head office › Level 1' })
  })

  it("lists a client's sites under its name once clients exist", () => {
    const groups = suggestionGroups({ ...base, client: { name: 'Northbank College', siteIds: [2] } }, t)
    expect(groups[0]).toMatchObject({ key: 'client', heading: 'Northbank College' })
    expect(groups[0].rows.map((r) => r.name)).toEqual(['Workshop'])
  })

  it("lists a client's person's sites above their own addresses, and anyone else's addresses first", () => {
    const requester = { uuid: 'u1', name: 'Priya Raman' }
    const addresses = [address(2, { is_primary: true })]
    const client = { id: 7, name: 'Acme Freight', siteIds: [1, 2] }
    // The requester belongs to the client: its sites lead.
    const theirs = suggestionGroups({ ...base, requester, addresses, client: { ...client, leads: true } }, t)
    expect(keys(theirs)).toEqual(['client', 'requester', 'actions'])
    expect(theirs[0].rows.map((r) => r.name)).toEqual(['Head office', 'Workshop'])
    expect(theirs[1].rows.map((r) => r.name)).toEqual(['place-picker-address-home'])
    // The ticket names a client the requester doesn't belong to: as before.
    const ticketOnly = suggestionGroups({ ...base, requester, addresses, client }, t)
    expect(keys(ticketOnly)).toEqual(['requester', 'client', 'actions'])
    // No client at all: the addresses, then the workspace's sites.
    const none = suggestionGroups({ ...base, requester, addresses }, t)
    expect(keys(none)).toEqual(['requester', 'sites', 'actions'])
    // A client with no live site leaves the addresses where they were.
    const empty = suggestionGroups({ ...base, requester, addresses, client: { id: 7, name: 'Acme Freight', siteIds: [3], leads: true } }, t)
    expect(keys(empty)).toEqual(['requester', 'actions'])
  })

  it("leads the requester's group with where they work, above their addresses and apart from a Work address", () => {
    const requester = { uuid: 'u1', name: 'Priya Raman' }
    const addresses = [address(1, { address_type: 'work' }), address(2, { is_primary: true })]
    const owned = [site(1, 'Head office', { client_id: 7 }), site(2, 'Workshop', { client_id: 7 })]
    const clientName = (id: number | null | undefined) => (id === 7 ? 'Acme' : null)
    const groups = suggestionGroups({ ...base, sites: owned, clientName, requester, addresses, workSite: { siteId: 1, locationId: 14 } }, t)
    expect(keys(groups)).toEqual(['requester', 'sites', 'actions'])
    expect(groups[0].rows.map((r) => r.name)).toEqual(['place-picker-works-at', 'place-picker-address-home', 'place-picker-address-work'])
    expect(groups[0].rows[0]).toMatchObject({
      key: 'works-at:1:14',
      detail: 'Acme › Head office › Level 2',
      choice: { kind: 'site', siteId: 1, locationId: 14, label: 'Head office › Level 2' },
    })
    // With no client, the path alone; at the site itself, the site alone.
    const plain = suggestionGroups({ ...base, requester, addresses, workSite: { siteId: 2, locationId: null } }, t)
    expect(plain[0].rows[0]).toMatchObject({ name: 'place-picker-works-at', detail: 'Workshop', choice: { kind: 'site', siteId: 2, locationId: null } })
  })

  it('puts the group with where they work above their client’s sites, even with no address of theirs', () => {
    const requester = { uuid: 'u1', name: 'Priya Raman' }
    const client = { id: 7, name: 'Acme Freight', siteIds: [1, 2], leads: true }
    const groups = suggestionGroups({ ...base, requester, addresses: [address(2)], client, workSite: { siteId: 1, locationId: null } }, t)
    expect(keys(groups)).toEqual(['requester', 'client', 'actions'])
    expect(groups[0].rows.map((r) => r.name)).toEqual(['place-picker-works-at', 'place-picker-address-home'])
    // The client's list stays whole: the site is in both.
    expect(groups[1].rows.map((r) => r.name)).toEqual(['Head office', 'Workshop'])
    const alone = suggestionGroups({ ...base, requester, addresses: [], client, workSite: { siteId: 1, locationId: null } }, t)
    expect(keys(alone)).toEqual(['requester', 'client', 'actions'])
    // With no work site, the client's sites still lead (W9).
    const none = suggestionGroups({ ...base, requester, addresses: [address(2)], client }, t)
    expect(keys(none)).toEqual(['client', 'requester', 'actions'])
  })

  it('leaves where they work out for an archived site or an address-only picker, and an archived location falls back to the site', () => {
    const requester = { uuid: 'u1', name: 'Priya Raman' }
    const archived = suggestionGroups({ ...base, requester, workSite: { siteId: 3, locationId: null } }, t)
    expect(keys(archived)).toEqual(['sites', 'actions'])
    const addressOnly = suggestionGroups({ ...base, accepts: 'address', requester, workSite: { siteId: 1, locationId: null } }, t)
    expect(addressOnly.find((g) => g.key === 'requester')).toBeUndefined()
    const gone = [loc(10, 1, null, 'Level 1'), { ...loc(14, 1, null, 'Level 2'), archived_at: 'x' }]
    const fallback = suggestionGroups({ ...base, locations: gone, requester, workSite: { siteId: 1, locationId: 14 } }, t)
    expect(fallback[0].rows[0]).toMatchObject({ key: 'works-at:1:0', detail: 'Head office', choice: { siteId: 1, locationId: null } })
  })

  it("names no client under the client's own heading, and every other site's", () => {
    const owned = [site(1, 'Head office', { client_id: 7 }), site(2, 'Workshop', { client_id: 7 })]
    const clientName = (id: number | null | undefined) => (id === 7 ? 'Acme Freight' : null)
    const under = suggestionGroups({ ...base, sites: owned, clientName, client: { id: 7, name: 'Acme Freight', siteIds: [1, 2] } }, t)
    expect(under[0].rows.map((r) => r.detail)).toEqual(['1 Moray St, Southbank', '2 Moray St, Southbank'])
    const loose = suggestionGroups({ ...base, sites: owned, clientName }, t)
    expect(loose[0].rows[0].detail).toBe('Acme Freight · 1 Moray St, Southbank')
  })

  it('leaves out archived sites, a recent already listed, and the pin with the map off', () => {
    const groups = suggestionGroups({ ...base, canPin: false, recents: [{ siteId: 1, locationId: null }, { siteId: 3, locationId: null }] }, t)
    expect(keys(groups)).toEqual(['sites'])
  })

  it('caps the sites and says how many more there are', () => {
    const many = Array.from({ length: 9 }, (_, i) => site(i + 1, `Site ${i + 1}`))
    const [sites] = suggestionGroups({ ...base, sites: many, canPin: false }, t)
    expect(sites.rows).toHaveLength(6)
    expect(sites.foot).toBe('place-picker-more-sites(3)')
  })

  it('offers to name the job’s own address', () => {
    const groups = suggestionGroups({ ...base, sites: [], canPin: false, nameable: true }, t)
    expect(groups[0].rows.map((r) => r.action)).toEqual(['name'])
  })
})

describe('find', () => {
  const base = { sites: SITES, locations: LOCS, canSearch: true, canPin: true, canType: true }

  it('filters sites and locations by name, each location with its path', () => {
    const groups = findGroups({ ...base, query: 'stu' }, t)
    expect(groups[0].rows[0]).toMatchObject({ name: 'Studio B', detail: 'Head office › Level 1' })
    expect(groups[0].rows[0].choice).toMatchObject({ kind: 'site', siteId: 1, locationId: 13, label: 'Head office › Level 1 › Studio B' })
    expect(groups[1].rows[0]).toMatchObject({ action: 'search', name: 'place-picker-search-addresses(stu)' })
  })

  it('with no match, the one row is the way on to an address search', () => {
    const groups = findGroups({ ...base, query: 'stuido b' }, t)
    expect(groups).toHaveLength(1)
    expect(groups[0].rows[0].name).toBe('place-picker-no-match-search(stuido b)')
  })

  it("names each site's client once clients exist, and finds a client's sites by its name", () => {
    const owned = [site(1, 'Head office', { client_id: 7 }), site(2, 'Head office', { client_id: 8 }), site(4, 'Workshop')]
    const clientName = (id: number | null | undefined) => (id === 7 ? 'Acme Freight' : id === 8 ? 'Bolt Electrical' : null)
    const found = findGroups({ ...base, sites: owned, query: 'head', clientName }, t)
    expect(found[0].rows.map((r) => r.detail)).toEqual(['Acme Freight · 1 Moray St, Southbank', 'Bolt Electrical · 2 Moray St, Southbank'])
    const byClient = findGroups({ ...base, sites: owned, query: 'bolt', clientName }, t)
    expect(byClient[0].rows.map((r) => r.choice)).toMatchObject([{ siteId: 2 }])
    const inside = findGroups({ ...base, sites: owned, query: 'studio', clientName }, t)
    expect(inside[0].rows[0].detail).toBe('Acme Freight › Head office › Level 1')
  })

  it('with search off, keeps an address as typed, and never for an asset', () => {
    const typed = findGroups({ ...base, canSearch: false, query: '12 high st' }, t)
    expect(typed[0].rows[0]).toMatchObject({ action: 'typed', choice: { kind: 'typed', text: '12 high st' } })
    // A name that matched isn't an address.
    expect(findGroups({ ...base, canSearch: false, query: 'stu' }, t).flatMap((g) => g.rows).some((r) => r.action)).toBe(false)
    const asset = findGroups({ ...base, canSearch: false, canType: false, query: 'nothing here' }, t)
    expect(asset[0]).toMatchObject({ key: 'none', foot: 'place-picker-no-match(nothing here)' })
  })
})

describe('address search', () => {
  const result = (extra: Partial<LocationSearchResult>): LocationSearchResult => ({
    status: 'declined', candidates: [], reason: null, message: null, country: 'AU', country_from: null, countries: ['AU', 'NZ'], ...extra,
  })

  it('words each precision, and never says approximate without its reason', () => {
    expect(precisionWords(candidate(), t)).toBe('place-picker-precision-house')
    expect(precisionWords(candidate({ place_confirmed: false }), t)).toBe('place-picker-precision-house-unconfirmed')
    expect(precisionWords(candidate({ precision: 'street' }), t)).toBe('place-picker-precision-street')
    expect(precisionWords(candidate({ precision: 'locality' }), t)).toBe('place-picker-precision-town')
  })

  it('lists five candidates at most', () => {
    const rows = candidateRows(result({ status: 'found', candidates: Array.from({ length: 7 }, () => candidate()) }), t)
    expect(rows).toHaveLength(5)
  })

  it('says why a search was declined', () => {
    expect(declinedView(result({ reason: 'postal_address' }), t, { canPin: true }).message).toBe('place-picker-declined-po-box')
    const country = declinedView(result({ reason: 'country_not_covered', country: 'DE' }), t, { canPin: true, locale: 'en' })
    expect(country.message).toBe('place-picker-declined-country-pin(Germany)')
    expect(country.countries).toEqual(['AU', 'NZ'])
    expect(declinedView(result({ reason: 'country_needed', country: null }), t, { canPin: false }).countries).toEqual(['AU', 'NZ'])
    expect(declinedView(result({ reason: 'not_found' }), t, { canPin: false }).message).toBe('place-picker-declined-not-found-plain')
    // Not found in the country searched: the others are still offered.
    expect(declinedView(result({ reason: 'not_found' }), t, { canPin: false }).countries).toEqual(['NZ'])
    expect(declinedView(result({ reason: 'unreadable' }), t, { canPin: false }).countries).toEqual(['NZ'])
  })

  it('reads the street from a candidate, and none from a town', () => {
    expect(candidateStreet(candidate())).toBe('3/12 Raleigh St')
    expect(candidateStreet(candidate({ label: 'Unit 3, 12 Raleigh St, Windsor VIC 3181' }))).toBe('Unit 3, 12 Raleigh St')
    expect(candidateStreet(candidate({ precision: 'locality', label: 'Windsor VIC 3181' }))).toBeNull()
  })
})

describe('where at a site', () => {
  it('puts anywhere first and chosen, then the locations in outline order', () => {
    const rows = whereRows(SITES[0], LOCS, null, t)
    expect(rows.map((r) => [r.name, r.level ?? null, !!r.chosen])).toEqual([
      ['place-picker-anywhere(Head office)', null, true],
      ['Level 1', 0, false],
      ['Studio B', 1, false],
      ['Level 2', 0, false],
    ])
  })

  it('is empty for a site with nothing inside', () => {
    expect(whereRows(SITES[1], LOCS, null, t)).toEqual([])
  })
})

describe('what a choice becomes', () => {
  const siteAt: PlaceChoice = { kind: 'site', siteId: 1, locationId: 13, label: 'x' }
  const found: PlaceChoice = { kind: 'candidate', candidate: candidate(), label: 'x' }
  const pin: PlaceChoice = { kind: 'pin', latitude: -37.8, longitude: 144.9, label: 'x' }

  it("a ticket's place: a site, a person's address, a candidate with its street, typed text, a pin", () => {
    expect(ticketPlaceBody(siteAt)).toEqual({ site_id: 1, location_id: 13 })
    expect(ticketPlaceBody({ kind: 'site', siteId: 1, locationId: null, label: 'x' })).toEqual({ site_id: 1 })
    expect(ticketPlaceBody({ kind: 'person_address', addressId: 7, personUuid: 'u1', label: 'x', address: address(7) })).toEqual({ address_id: 7 })
    // The candidate carries the town; the street goes beside it.
    expect(ticketPlaceBody(found)).toMatchObject({ address: { street: '3/12 Raleigh St' }, candidate: { precision: 'house', locality: 'Windsor', position: { lat: -37.85, lon: 144.99 } } })
    expect(ticketPlaceBody({ kind: 'typed', text: '12 high st', label: 'x' })).toEqual({ address: { street: '12 high st' } })
    expect(ticketPlaceBody(pin)).toEqual({ pin: { latitude: -37.8, longitude: 144.9 } })
  })

  it("an asset's place is a site: anything else is named first", () => {
    expect(moveTarget(siteAt)).toEqual({ site_id: 1, location_id: 13 })
    expect(moveTarget(found)).toBeNull()
    expect(needsName(found, 'site')).toBe(true)
    expect(needsName(pin, 'site')).toBe(true)
    expect(needsName(siteAt, 'site')).toBe(false)
    expect(needsName(found, 'any')).toBe(false)
  })

  it('a named address becomes a site, a home stays a home, and a pin is set after', () => {
    expect(siteFromChoice(found as never, ' Raman house ').body).toMatchObject({ name: 'Raman house', street: '3/12 Raleigh St', city: 'Windsor', postal_code: '3181', country: 'AU' })
    const home = siteFromChoice({ kind: 'person_address', addressId: 7, personUuid: 'u1', label: 'x', address: address(7) }, 'Home')
    expect(home.body).toMatchObject({ residential: true, origin_person_uuid: 'u1', street: '27 Earl St' })
    expect(siteFromChoice(pin as never, 'Gate 4')).toEqual({ body: { name: 'Gate 4' }, pinAfter: { latitude: -37.8, longitude: 144.9 } })
  })
})

describe('where a dropped pin starts', () => {
  it('prefers the place being corrected, then the requester, then the sites', () => {
    expect(pinStart({ latitude: 1, longitude: 2 }, [], SITES)).toEqual({ lat: 1, lon: 2, zoom: 17 })
    expect(pinStart(null, [{ pin: { latitude: 3, longitude: 4 } }], SITES)).toEqual({ lat: 3, lon: 4, zoom: 16 })
    expect(pinStart(null, [], SITES)?.zoom).toBe(11)
    expect(pinStart(null, [], [])).toBeNull()
  })
})

describe('fitsWorkSite', () => {
  it('keeps the server’s rule: no home, and a client’s site only for its people or people with no client', () => {
    expect(fitsWorkSite({ client_id: null, residential: false }, 7)).toBe(true)
    expect(fitsWorkSite({ client_id: 7, residential: false }, 7)).toBe(true)
    expect(fitsWorkSite({ client_id: 7, residential: false }, null)).toBe(true)
    expect(fitsWorkSite({ client_id: 8, residential: false }, 7)).toBe(false)
    expect(fitsWorkSite({ client_id: 7, residential: true }, 7)).toBe(false)
    expect(fitsWorkSite({ client_id: null, residential: true }, null)).toBe(false)
  })
})
