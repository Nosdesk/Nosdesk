import { describe, expect, it } from 'vitest'
import type { PlaceTimelineEntry } from '@nosdesk/core/types/places'
import type { Translate } from '../placesModel'
import { timelineLine } from '../timelineWords'

const t: Translate = (key, args) => (args ? `${key}(${Object.values(args).join(',')})` : key)

const base = { key: 'k', asset_id: null, day: '2026-11-23', at: null, recorded_at: null, recorded_by: null, actor_uuid: null }
function move(kind: 'in' | 'out' | 'within', from: string | null, to: string | null): PlaceTimelineEntry {
  const place = (label: string | null) => (label ? { site_id: 1, location_id: 13, label } : null)
  return {
    ...base,
    source: 'move',
    kind,
    data: {
      id: 1,
      asset_id: 7,
      from: place(from),
      to: place(to),
      occurred_at: '2026-11-23T00:00:00Z',
      sets_home: false,
      reason: 'manual',
      standin_id: null,
      ticket_id: null,
      record_id: null,
      loan_id: null,
      note: null,
      source: 'manual',
      recorded_at: '2026-11-23T00:00:00Z',
      recorded_by: null,
      asset: { id: 7, name: 'Camera 2' },
    },
  } as PlaceTimelineEntry
}

describe('a place timeline entry in words', () => {
  it('says where an asset came from, and where in the site it landed', () => {
    const line = timelineLine(move('in', 'Warehouse', 'Head office › Level 1 › Studio B'), t, 'Head office')
    expect(line.text).toBe('places-timeline-arrived-from(Camera 2,Warehouse)')
    expect(line.facts.map((f) => f.text)).toEqual(['Studio B'])
    expect(line.to).toBe('/assets/7')
  })

  it('says where an asset went', () => {
    expect(timelineLine(move('out', 'Head office', 'Warehouse › Bench'), t, 'Head office').text).toBe(
      'places-timeline-left-for(Camera 2,Warehouse › Bench)',
    )
  })

  it('names a move inside the site by its locations alone', () => {
    const line = timelineLine(move('within', 'Head office › Studio B', 'Head office › Studio A'), t, 'Head office')
    expect(line.text).toBe('places-timeline-moved-to(Camera 2,Studio A)')
    expect(line.facts[0].text).toBe('places-timeline-from(Studio B)')
  })

  it('names the fields an edit changed and never their values', () => {
    const line = timelineLine(
      { ...base, source: 'edit', data: { location_id: null, changes: ['address', 'time_zone'] } },
      t,
      'Head office',
    )
    expect(line.text).toBe('places-timeline-changed(places-change-address, places-change-time-zone)')
  })

  it('marks a new site, and a new location by name', () => {
    expect(timelineLine({ ...base, source: 'marker', kind: 'added', data: { location_id: null, name: 'Head office' } }, t, 'Head office').text).toBe(
      'places-timeline-added',
    )
    expect(timelineLine({ ...base, source: 'marker', kind: 'added', data: { location_id: 13, name: 'Studio B' } }, t, 'Head office').text).toBe(
      'places-timeline-location-added(Studio B)',
    )
  })

  it('links a ticket by its number', () => {
    const line = timelineLine(
      { ...base, source: 'ticket', data: { id: 400, number: 412, title: 'Lens fault', state: { id: 1, name: 'Open', category: 'backlog' }, place: { site_id: 1, location_id: 13, label: 'Head office › Studio B' } } },
      t,
      'Head office',
    )
    expect([line.number, line.text, line.to]).toEqual([412, 'Lens fault', '/tickets/412'])
    expect(line.facts.map((f) => f.text)).toEqual(['Open', 'Studio B'])
  })
})
