import { afterEach, describe, expect, it } from 'vitest'
import { getDateConfig, setDateConfig } from '@nosdesk/core/utils/dateUtils'
import type { AssetTimelineEntry } from '@nosdesk/core/types/asset'
import { clockOf, dayOf, foldStandinMoves, momentOf, placeLeaf, recordedLater } from '../assetTimeline'

// A record's time of day is the workspace's wall clock, whatever zone the
// browser is in, and reads back as it was typed.

const saved = getDateConfig()
afterEach(() => setDateConfig(saved))

describe('assetTimeline', () => {
  it('turns a day and a time into an instant in the workspace zone and back', () => {
    setDateConfig({ defaultTimezone: 'Australia/Sydney' })
    const at = momentOf('2023-05-03', '09:30')
    expect(at).toBe('2023-05-02T23:30:00.000Z')
    expect(clockOf(at)).toBe('09:30')
    expect(dayOf(at)).toBe('2023-05-03')

    setDateConfig({ defaultTimezone: 'America/New_York' })
    const evening = momentOf('2023-11-05', '23:45')
    expect(evening).toBe('2023-11-06T04:45:00.000Z')
    expect(clockOf(evening)).toBe('23:45')
    expect(dayOf(evening)).toBe('2023-11-05')
  })

  it('counts a record as written later from the second day on', () => {
    setDateConfig({ defaultTimezone: 'UTC' })
    expect(recordedLater({ day: '2026-06-09', recorded_at: '2026-06-10T23:00:00Z' })).toBe(false)
    expect(recordedLater({ day: '2026-06-09', recorded_at: '2026-06-11T00:30:00Z' })).toBe(true)
  })

  it('folds the moves a stand-in was made with into its row, and no others', () => {
    const at = '2026-03-03T01:00:00Z'
    const envelope = { asset_id: 14, day: '2026-03-03', recorded_at: at, recorded_by: null, actor_uuid: null }
    const move = (id: number, reason: string, standinId: number | null, when = at) =>
      ({
        ...envelope,
        key: `move:${id}`,
        source: 'move',
        at: when,
        data: { id, asset_id: 14, reason, standin_id: standinId, from: null, to: null },
      }) as unknown as AssetTimelineEntry
    const span = (kind: 'started' | 'ended', role: 'original' | 'standin') =>
      ({
        ...envelope,
        key: `standin:5:${kind}`,
        source: 'standin',
        kind,
        at,
        data: { id: 5, role },
      }) as unknown as AssetTimelineEntry

    // The original left for repair as its stand-in started: one event.
    const away = foldStandinMoves([span('started', 'original'), move(1, 'repair', null), move(2, 'move', null)], 14)
    expect([...away.folded]).toEqual(['move:1'])
    expect(away.moves.get('standin:5:started')?.id).toBe(1)

    // The stand-in's own move names the span.
    const into = foldStandinMoves([span('started', 'standin'), move(3, 'standin_start', 5)], 14)
    expect([...into.folded]).toEqual(['move:3'])

    // A move for another span, or at another time, stays a row of its own.
    const other = foldStandinMoves(
      [span('ended', 'standin'), move(4, 'standin_end', 6), move(5, 'standin_end', 5, '2026-03-09T01:00:00Z')],
      14,
    )
    expect(other.folded.size).toBe(0)

    // A repair trip never folds into the stand-in's side of the span.
    expect(foldStandinMoves([span('started', 'standin'), move(6, 'repair', null)], 14).folded.size).toBe(0)
  })

  it('names a place by the last level of its path', () => {
    expect(placeLeaf('Head office › Level 1 › Studio B')).toBe('Studio B')
    expect(placeLeaf('Workshop')).toBe('Workshop')
    expect(placeLeaf(null)).toBeNull()
  })
})
