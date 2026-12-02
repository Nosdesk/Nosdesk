import { describe, expect, it } from 'vitest'
import { searchTypes } from '@/composables/useGlobalSearch'

// Places are opt-in on the server: a site or a location comes back only to
// a search whose `types` names one. The palette names them for staff.
describe('the kinds a search asks for', () => {
  it('names every kind, places included, for someone who can open Places', () => {
    const types = searchTypes(undefined, true)!.split(',')
    expect(types).toEqual(expect.arrayContaining(['ticket', 'documentation', 'device', 'user', 'project', 'comment', 'attachment', 'site', 'site_location']))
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
  })
})
