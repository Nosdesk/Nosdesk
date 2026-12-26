/**
 * Common layouts for the locations inside a site: a catalogue an admin
 * picks from. Nothing here is seeded into a workspace. Someone ticks what
 * their building has, renames freely, and only then are locations made.
 *
 * Names are Fluent keys (`places-catalogue-<layout>-<key>`), so a layout
 * arrives in the workspace's language and is plain text from then on.
 */
export interface CatalogueItem {
  key: string
  /** 0 at the top of the layout. */
  depth: number
}

export interface CatalogueLayout {
  id: string
  items: CatalogueItem[]
}

const top = (key: string): CatalogueItem => ({ key, depth: 0 })
const under = (key: string): CatalogueItem => ({ key, depth: 1 })

export const LOCATION_CATALOGUE: readonly CatalogueLayout[] = [
  {
    id: 'office',
    items: [top('reception'), top('meeting-room'), top('comms-room'), top('store-room'), top('kitchen')],
  },
  {
    id: 'levels',
    items: [top('ground-floor'), top('level-1'), top('level-2'), top('basement')],
  },
  {
    id: 'school',
    items: [top('front-office'), top('block-a'), under('room-1'), under('room-2'), top('library'), top('hall')],
  },
  {
    id: 'broadcast',
    items: [top('studio-a'), top('studio-b'), top('control-room'), top('rack-room'), top('edit-suite')],
  },
  {
    id: 'workshop',
    items: [top('bench'), top('loan-shelf'), top('quarantine'), top('parts-store')],
  },
]

export interface CataloguePick {
  key: string
  name: string
  depth: number
  ticked: boolean
}

/**
 * The ticked rows as outline items. A row whose parent is unticked moves up
 * to the nearest ticked level above it, so the outline never nests under a
 * name that isn't being made.
 */
export function pickedOutline(picks: readonly CataloguePick[]): { name: string; depth: number }[] {
  const out: { name: string; depth: number }[] = []
  // The outline depth of the nearest ticked row at each catalogue depth.
  const tickedAt: (number | null)[] = []
  for (const pick of picks) {
    tickedAt.length = pick.depth
    const parents = tickedAt.filter((d): d is number => typeof d === 'number')
    const depth = parents.length ? parents[parents.length - 1] + 1 : 0
    if (pick.ticked && pick.name.trim() !== '') {
      out.push({ name: pick.name.trim(), depth })
      tickedAt[pick.depth] = depth
    } else {
      tickedAt[pick.depth] = null
    }
  }
  return out
}
