/**
 * Where a name goes beside its mark on <LocationMap>. Plain geometry in map
 * pixels, so the frame loop can run it without touching the DOM and a spec
 * can run it without a browser.
 */

/** A box: left, top, width, height. */
export type Box = readonly [x: number, y: number, w: number, h: number]

export type MarkShape = 'pin' | 'area' | 'cluster'

interface MarkGeometry {
  /** The box the mark covers, from its point. */
  box: Box
  /** The height a side name centres on: a pin's head, a circle's middle. */
  mid: number
  /** A side name's offset from the point. */
  side: number
  /** A name below starts here; a name above ends here. */
  below: number
  above: number
}

const GEOMETRY: Record<MarkShape, MarkGeometry> = {
  // The selected pin grows by a quarter, so a name above keeps clear of it.
  pin: { box: [-14, -42, 28, 42], mid: -26, side: 18, below: 6, above: -48 },
  area: { box: [-28, -28, 56, 56], mid: 0, side: 32, below: 34, above: -34 },
  cluster: { box: [-18, -18, 36, 36], mid: 0, side: 22, below: 24, above: -24 },
}

/** How much of a name must stay beside its mark when it slides along it. */
const TOUCH = 10
/** Room kept between a name and the map's edge. */
const EDGE = 4
/** Room kept between a name and an overlay or another name. */
const NAME_GAP = 4
/** Room kept between a name and another mark. */
const MARK_GAP = 1

export function markBox(shape: MarkShape): Box {
  return GEOMETRY[shape].box
}

export function overlaps([ax, ay, aw, ah]: Box, [bx, by, bw, bh]: Box, gap: number): boolean {
  return ax < bx + bw + gap && ax + aw + gap > bx && ay < by + bh + gap && ay + ah + gap > by
}

export interface LabelArea {
  width: number
  /** The lowest a name may reach: above the credit and any foot line. */
  bottom: number
}

interface Spot {
  /** Where the name sits from the point when nothing is in the way. */
  dx: number
  dy: number
  /** The axis it may slide along, and how far, while it still touches the mark. */
  axis: 'x' | 'y'
  min: number
  max: number
}

/** Right, left, below, above. A side name may slide up or down the mark,
 *  and a name above or below may slide left or right along it. */
function spots(shape: MarkShape, w: number, h: number): Spot[] {
  const g = GEOMETRY[shape]
  const [bx, by, bw, bh] = g.box
  const vertical = { axis: 'y' as const, min: by - h + TOUCH, max: by + bh - TOUCH }
  const across = { axis: 'x' as const, min: bx - w + TOUCH, max: bx + bw - TOUCH }
  return [
    { dx: g.side, dy: g.mid - h / 2, ...vertical },
    { dx: -g.side - w, dy: g.mid - h / 2, ...vertical },
    { dx: -w / 2, dy: g.below, ...across },
    { dx: -w / 2, dy: g.above - h, ...across },
  ]
}

export interface LabelSpot {
  /** The name's offset from the mark's point. */
  dx: number
  dy: number
  /** Its width: the full width, or less when it's cut short to fit. */
  w: number
}

/**
 * Where a name of size `w` by `h` goes beside a mark at `at`, or `null`
 * when it fits nowhere. It stays inside the map, clear of `taken` (overlays
 * such as the zoom buttons, and names placed already) and of `marks` (every
 * other mark). On each side it first tries the middle, then slides along
 * the mark to just past whatever is in the way, so a name by the zoom
 * buttons tucks in under or beside them. Failing that, a name may be cut
 * short (the caller draws the ellipsis) to the room there is on a side,
 * down to `minW`.
 */
export function placeLabel(
  at: { x: number; y: number },
  w: number,
  h: number,
  shape: MarkShape,
  area: LabelArea,
  taken: readonly Box[],
  marks: readonly Box[],
  minW = w,
): LabelSpot | null {
  for (const s of spots(shape, w, h)) {
    const spot = slide(at, w, h, s, area, taken, marks)
    if (spot) return { dx: spot[0], dy: spot[1], w }
  }
  if (minW >= w) return null
  const g = GEOMETRY[shape]
  const across = area.width - 2 * EDGE
  const room = [area.width - EDGE - (at.x + g.side), at.x - g.side - EDGE, across, across]
  for (let i = 0; i < room.length; i++) {
    const cut = Math.floor(Math.min(w, room[i]))
    if (cut < minW || cut >= w) continue
    const spot = slide(at, cut, h, spots(shape, cut, h)[i], area, taken, marks)
    if (spot) return { dx: spot[0], dy: spot[1], w: cut }
  }
  return null
}

/** The first free place along one spot's slide, nearest its middle. */
function slide(
  at: { x: number; y: number },
  w: number,
  h: number,
  s: Spot,
  area: LabelArea,
  taken: readonly Box[],
  marks: readonly Box[],
): [number, number] | null {
  const fits = (x: number, y: number) =>
    x >= EDGE &&
    y >= EDGE &&
    x + w <= area.width - EDGE &&
    y + h <= area.bottom &&
    !taken.some((b) => overlaps([x, y, w, h], b, NAME_GAP)) &&
    !marks.some((b) => overlaps([x, y, w, h], b, MARK_GAP))
  // Every place along the slide worth a try: the middle, the map's edges,
  // and just clear of each box that sits across the way.
  const tries = [s.axis === 'x' ? s.dx : s.dy]
  if (s.axis === 'x') {
    const y = at.y + s.dy
    tries.push(EDGE - at.x, area.width - EDGE - w - at.x)
    for (const [b, gap] of boxes(taken, marks)) {
      if (y < b[1] + b[3] + gap && y + h + gap > b[1]) tries.push(b[0] - gap - w - at.x, b[0] + b[2] + gap - at.x)
    }
  } else {
    const x = at.x + s.dx
    tries.push(EDGE - at.y, area.bottom - h - at.y)
    for (const [b, gap] of boxes(taken, marks)) {
      if (x < b[0] + b[2] + gap && x + w + gap > b[0]) tries.push(b[1] - gap - h - at.y, b[1] + b[3] + gap - at.y)
    }
  }
  const first = tries[0]
  const ordered = tries
    .map((v) => Math.round(v))
    .filter((v) => v >= s.min && v <= s.max)
    .sort((a, b) => Math.abs(a - first) - Math.abs(b - first))
  for (const v of ordered) {
    const dx = s.axis === 'x' ? v : Math.round(s.dx)
    const dy = s.axis === 'y' ? v : Math.round(s.dy)
    if (fits(at.x + dx, at.y + dy)) return [dx, dy]
  }
  return null
}

function* boxes(taken: readonly Box[], marks: readonly Box[]): Generator<[Box, number]> {
  for (const b of taken) yield [b, NAME_GAP]
  for (const b of marks) yield [b, MARK_GAP]
}
