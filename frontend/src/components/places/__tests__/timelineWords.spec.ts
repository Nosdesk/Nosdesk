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

  it('says who stood in for whom, and for how long once it ended', () => {
    const span = (kind: 'started' | 'ended', standin: { id: number; name: string } | null): PlaceTimelineEntry => ({
      ...base,
      source: 'standin',
      kind,
      data: {
        id: 5,
        original: { id: 7, name: 'Camera 2' },
        standin,
        standin_label: standin?.name ?? 'Rental from Videocraft',
        described: standin === null,
        place: { site_id: 1, location_id: 13, label: 'Head office › Studio B' },
        started_at: '2026-03-03T00:00:00Z',
        ended_at: kind === 'ended' ? '2026-03-17T00:00:00Z' : null,
        end_reason: kind === 'ended' ? 'returned' : null,
        days: 14,
        ticket_id: null,
        record_id: null,
        loan_id: null,
      },
    })
    const started = timelineLine(span('started', { id: 21, name: 'Loaner camera 4' }), t, 'Head office')
    expect([started.text, started.to]).toEqual(['places-timeline-standin-started(Loaner camera 4,Camera 2)', '/assets/21'])
    expect(started.facts.map((f) => f.text)).toEqual(['Studio B'])
    const ended = timelineLine(span('ended', null), t, 'Head office')
    expect([ended.text, ended.to]).toEqual(['places-timeline-standin-ended(Rental from Videocraft,Camera 2)', '/assets/7'])
    expect(ended.facts.map((f) => f.text)).toEqual(['Studio B', 'places-timeline-standin-days(14)'])

    // A span opened with a repair record says the original left for repair.
    const repair = span('started', { id: 21, name: 'Loaner camera 4' })
    if (repair.source === 'standin') repair.data.record_id = 40
    expect(timelineLine(repair, t, 'Head office').text).toBe(
      'places-timeline-standin-left-for-repair(Loaner camera 4,Camera 2)',
    )
    // One that became the replacement says so, and never that anything came back.
    const kept = span('ended', { id: 21, name: 'Loaner camera 4' })
    if (kept.source === 'standin') kept.data.end_reason = 'became_replacement'
    expect(timelineLine(kept, t, 'Head office').text).toBe(
      'places-timeline-standin-became-replacement(Loaner camera 4,Camera 2)',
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
