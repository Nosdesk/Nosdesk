import { describe, expect, it } from 'vitest'
import { markBox, overlaps, placeLabel, type Box } from '../mapLabels'

const AREA = { width: 480, bottom: 246 }
/** The zoom buttons in the top right corner. */
const CONTROLS: Box = [438, 8, 34, 66]
const W = 100
const H = 20

const boxAt = (at: { x: number; y: number }, spot: { dx: number; dy: number; w: number }): Box => [at.x + spot.dx, at.y + spot.dy, spot.w, H]
const pinAt = (x: number, y: number): Box => {
  const [dx, dy, w, h] = markBox('pin')
  return [x + dx, y + dy, w, h]
}

describe('placeLabel', () => {
  it('puts a name to the right of a pin, level with its head, when there is room', () => {
    expect(placeLabel({ x: 200, y: 150 }, W, H, 'pin', AREA, [], [])).toEqual({ dx: 18, dy: -36, w: W })
  })

  it('moves to the left near the right edge', () => {
    expect(placeLabel({ x: 420, y: 150 }, W, H, 'pin', AREA, [], [])).toEqual({ dx: -118, dy: -36, w: W })
  })

  it('slides a side name down from the top edge while it still touches the pin', () => {
    const spot = placeLabel({ x: 200, y: 30 }, W, H, 'pin', AREA, [], [])!
    expect(spot.dx).toBe(18)
    expect(30 + spot.dy).toBe(4)
  })

  it('tucks a name under a pin in beside the zoom buttons', () => {
    const at = { x: 400, y: 70 }
    const spot = placeLabel(at, W, H, 'pin', AREA, [CONTROLS], [pinAt(330, 70)])!
    expect(spot).not.toBeNull()
    const box = boxAt(at, spot)
    expect(spot.dy).toBe(6)
    expect(overlaps(box, CONTROLS, 4)).toBe(false)
    expect(box[0] <= at.x && box[0] + box[2] >= at.x).toBe(true)
  })

  it('gives up when nothing beside the pin is free', () => {
    expect(placeLabel({ x: 450, y: 60 }, W, H, 'pin', AREA, [CONTROLS], [pinAt(370, 60)])).toBeNull()
  })

  it('keeps clear of names already placed and of the foot', () => {
    const at = { x: 200, y: 150 }
    const first = boxAt(at, { dx: 18, dy: -36, w: W })
    const spot = placeLabel(at, W, H, 'pin', AREA, [first], [])!
    expect(overlaps(boxAt(at, spot), first, 4)).toBe(false)
    const low = placeLabel({ x: 200, y: 260 }, W, H, 'pin', AREA, [], [])!
    expect(260 + low.dy + H).toBeLessThanOrEqual(AREA.bottom)
  })

  it('cuts a long name short to the room beside the pin, never below the least worth showing', () => {
    // A short map: nothing fits above or below the pin.
    const narrow = { width: 300, bottom: 80 }
    const long = 200
    // No side holds the whole name: the right holds 128 of it.
    const spot = placeLabel({ x: 150, y: 60 }, long, H, 'pin', narrow, [], [], 96)!
    expect(spot).not.toBeNull()
    expect(spot).toEqual({ dx: 18, dy: -36, w: 128 })
    expect(spot.w).toBeGreaterThanOrEqual(96)
    expect(150 + spot.dx + spot.w).toBeLessThanOrEqual(narrow.width - 4)
    // With no cut allowed, it doesn't fit.
    expect(placeLabel({ x: 150, y: 60 }, long, H, 'pin', narrow, [], [])).toBeNull()
  })
})
