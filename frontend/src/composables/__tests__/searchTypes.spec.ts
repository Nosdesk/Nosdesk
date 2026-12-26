import { describe, expect, it } from 'vitest'
import { ENTITY_DISPLAY_ORDER, ENTITY_TYPE_CONFIG, groupResultsByType, knownResults, type SearchResult } from '@nosdesk/core/types/search'
import { searchTypes } from '@/composables/useGlobalSearch'

// Places are opt-in on the server: a site or a location comes back only to
// a search whose `types` names one. The palette names them for staff.
describe('the kinds a search asks for', () => {
  it('names every kind, places included, for someone who can open Places', () => {
    const types = searchTypes(undefined, true)!.split(',')
    expect(types).toEqual(expect.arrayContaining(['ticket', 'documentation', 'device', 'user', 'project', 'comment', 'attachment', 'site', 'site_location', 'client']))
  })

  it('sends none for anyone else, so no place comes back', () => {
    expect(searchTypes(undefined, false)).toBeUndefined()
  })

  it('scoped to Places, asks for sites and the locations inside them', () => {
    expect(searchTypes('site', true)).toBe('site,site_location')
  })

  it('leaves any other scope as it is', () => {
    expect(searchTypes('ticket', true)).toBe('ticket')
    expect(searchTypes('site_location', true)).toBe('site_location')
    expect(searchTypes('client', true)).toBe('client')
  })
})

describe('a place in the results', () => {
  const hit = (id: string, entity_type: string, url: string): SearchResult =>
    ({ id, entity_type, entity_id: 4, title: id, preview: '', url, score: 1 }) as SearchResult
  const results = [
    hit('site-4', 'site', '/places/4'),
    hit('loc-6', 'site_location', '/places/4/6'),
    hit('client-1', 'client', '/clients/1'),
    hit('rack-2', 'rack', '/racks/2'),
  ]

  it('has a row and a group of its own, and a kind with none is left out', () => {
    const shown = knownResults(results)
    expect(shown.map((r) => r.id)).toEqual(['site-4', 'loc-6', 'client-1'])
    const grouped = groupResultsByType(shown)
    expect(grouped.sites.map((r) => r.url)).toEqual(['/places/4'])
    expect(grouped.siteLocations.map((r) => r.url)).toEqual(['/places/4/6'])
    expect(grouped.clients.map((r) => r.url)).toEqual(['/clients/1'])
  })

  it('is listed once, clients then sites after assets', () => {
    const keys = ENTITY_DISPLAY_ORDER.map((type) => ENTITY_TYPE_CONFIG[type].key)
    expect(new Set(keys).size).toBe(keys.length)
    expect(ENTITY_DISPLAY_ORDER.indexOf('client')).toBe(ENTITY_DISPLAY_ORDER.indexOf('device') + 1)
    expect(ENTITY_DISPLAY_ORDER.indexOf('site')).toBe(ENTITY_DISPLAY_ORDER.indexOf('client') + 1)
  })
})
