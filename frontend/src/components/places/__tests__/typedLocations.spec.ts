import { describe, expect, it } from 'vitest'
import type { LocationFromText, SiteFromText } from '@nosdesk/core/services/placesService'
import { insideDoneText, moveDoneText, rowsMoved, siteDoneText, sitesNamed, typedCounts, typedKey, typedLocations } from '../typedLocations'

// The typed locations Places offers to sort: the strings assets at no site
// carry, folded as the server matches them, so what is listed is exactly
// what a sort moves.

const t = (key: string, args?: Record<string, string | number>) => (args ? `${key} ${JSON.stringify(args)}` : key)

describe('typedLocations', () => {
  it('lists each string assets at no site carry, once in any case, with its assets', () => {
    const rows = typedLocations([
      { id: 3, location: 'Server room', site_id: null },
      { id: 1, location: ' server ROOM ', site_id: null },
      { id: 2, location: 'Server room' },
      { id: 4, location: 'Head office L2', site_id: null },
    ])
    expect(rows).toEqual([
      { key: 'head office l2', text: 'Head office L2', assetIds: [4] },
      { key: 'server room', text: 'Server room', assetIds: [1, 2, 3] },
    ])
  })

  it('leaves out text on an asset already at a site, where it is only a note', () => {
    const rows = typedLocations([
      { id: 1, location: 'Server room', site_id: 7 },
      { id: 2, location: 'Server room', site_id: null },
      { id: 3, location: 'Comms', site_id: 7 },
    ])
    expect(rows).toEqual([{ key: 'server room', text: 'Server room', assetIds: [2] }])
  })

  it('leaves out assets with no text, or only spaces', () => {
    expect(typedLocations([{ id: 1, location: null }, { id: 2, location: '   ' }, { id: 3 }])).toEqual([])
  })

  it('shows the spelling most of its assets use, and the oldest asset’s on a tie', () => {
    const rows = typedLocations([
      { id: 1, location: 'studio b' },
      { id: 2, location: 'Studio B' },
      { id: 3, location: 'Studio B' },
      { id: 4, location: 'STUDIO A' },
      { id: 5, location: 'studio a' },
    ])
    expect(rows.map((r) => r.text)).toEqual(['STUDIO A', 'Studio B'])
  })

  it('folds as the server does', () => {
    expect(typedKey('  Rack Room ')).toBe('rack room')
  })

  it('counts the strings and the assets carrying them', () => {
    const rows = typedLocations([
      { id: 1, location: 'A' },
      { id: 2, location: 'a' },
      { id: 3, location: 'B' },
    ])
    expect(typedCounts(rows)).toEqual({ names: 2, assets: 3 })
    expect(typedCounts([])).toEqual({ names: 0, assets: 0 })
  })
})

describe('rowsMoved', () => {
  it('counts a row sorted only once every asset of it moved', () => {
    const rows = typedLocations([
      { id: 1, location: 'A' },
      { id: 2, location: 'A' },
      { id: 3, location: 'B' },
    ])
    expect(rowsMoved(rows, [1, 3]).map((r) => r.text)).toEqual(['B'])
    expect(rowsMoved(rows, [1, 2, 3]).map((r) => r.text)).toEqual(['A', 'B'])
    expect(rowsMoved(rows, [])).toEqual([])
  })
})

describe('what a sort says it did', () => {
  it('names the place strings went inside, and how many assets moved there', () => {
    const made = [
      { moved_asset_ids: [1, 2] },
      { moved_asset_ids: [3] },
    ] as unknown as LocationFromText[]
    expect(insideDoneText(made, 'Head office › Level 2', t)).toBe(
      'places-typed-done-inside {"count":3,"place":"Head office › Level 2"}',
    )
  })

  it('names the site a string became, and how many assets moved there', () => {
    const made = { site: { name: 'Server room' }, moved_asset_ids: [4, 5] } as unknown as SiteFromText
    expect(siteDoneText(made, t)).toBe('places-typed-done-site {"count":2,"site":"Server room"}')
  })

  it('names the site a string’s assets moved to, and how many', () => {
    const made = { site: { name: 'Head office' }, moved_asset_ids: [6] } as unknown as SiteFromText
    expect(moveDoneText(made, 'Acme › Head office', t)).toBe('places-typed-done-move {"count":1,"site":"Acme › Head office"}')
  })
})

describe('sitesNamed', () => {
  const [row] = typedLocations([{ id: 1, location: ' Head Office ', site_id: null }])

  it('finds the live sites a string names, in any case and trimmed, one per client', () => {
    const sites = [
      { id: 4, name: 'head office', client_id: 2 },
      { id: 3, name: 'Head office ', client_id: null },
      { id: 5, name: 'Head office', client_id: 1, archived_at: '2026-12-01T00:00:00Z' },
      { id: 6, name: 'Head office annex', client_id: null },
    ]
    expect(sitesNamed(row, sites).map((s) => s.id)).toEqual([3, 4])
  })

  it('finds none when no live site has the name', () => {
    expect(sitesNamed(row, [{ id: 1, name: 'Workshop' }])).toEqual([])
  })
})
