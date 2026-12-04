/**
 * Typed locations: the words assets carried for where they were before
 * places existed ("Server room", "Head office L2"), as Places sorts them
 * into sites and the locations inside them.
 *
 * A string waits to be sorted while an asset at no site carries it. Placing
 * an asset keeps its text as a note and the move ledger says where it is
 * (P6), so the text on an asset at a site never counts. Leaving a string as
 * it is writes nothing: it stays on its assets and on this list.
 *
 * Strings group as the server matches them (`lower(btrim(location))`), so
 * "Server room" and " server ROOM " are one row, shown in the spelling most
 * of its assets use (the oldest asset's, on a tie).
 *
 * Read from the sync pool, so Places knows at once whether there is anything
 * to sort, and a string leaves the list as soon as its assets move.
 */
import type { LocationFromText, SiteFromText } from '@nosdesk/core/services/placesService'
import type { Translate } from './placesModel'

/** An asset as the pool holds it, as far as this reads it. */
export interface TypedAsset {
  id: number
  location?: string | null
  site_id?: number | null
}

/** One string waiting for a place, and the assets at no site carrying it. */
export interface TypedLocation {
  /** The string folded as the server matches it. */
  key: string
  /** The spelling most of its assets use; the oldest asset's on a tie. */
  text: string
  /** Ascending. */
  assetIds: number[]
}

/** How the server matches a string to the assets carrying it. */
export function typedKey(text: string): string {
  return text.trim().toLowerCase()
}

/** The strings assets at no site carry, by name. */
export function typedLocations(assets: readonly TypedAsset[]): TypedLocation[] {
  /** Each spelling's count and the oldest asset (lowest id) carrying it. */
  const groups = new Map<string, { spellings: Map<string, { count: number; first: number }>; ids: number[] }>()
  for (const asset of assets) {
    if (asset.site_id != null) continue
    const text = asset.location?.trim()
    if (!text) continue
    const key = typedKey(text)
    let group = groups.get(key)
    if (!group) {
      group = { spellings: new Map(), ids: [] }
      groups.set(key, group)
    }
    const spelling = group.spellings.get(text)
    if (spelling) {
      spelling.count += 1
      spelling.first = Math.min(spelling.first, asset.id)
    } else group.spellings.set(text, { count: 1, first: asset.id })
    group.ids.push(asset.id)
  }
  const out: TypedLocation[] = []
  for (const [key, group] of groups) {
    const [text] = [...group.spellings].sort((a, b) => b[1].count - a[1].count || a[1].first - b[1].first)[0]
    out.push({ key, text, assetIds: [...group.ids].sort((a, b) => a - b) })
  }
  return out.sort((a, b) => a.text.localeCompare(b.text, undefined, { sensitivity: 'base' }) || a.key.localeCompare(b.key))
}

/** How many strings wait, and how many assets carry them. */
export function typedCounts(rows: readonly TypedLocation[]): { names: number; assets: number } {
  return { names: rows.length, assets: rows.reduce((n, r) => n + r.assetIds.length, 0) }
}

/** The rows a sort emptied: every asset of theirs among those it moved. A
 *  row with an asset left behind stays listed, so the list never claims a
 *  move the server didn't make. */
export function rowsMoved(rows: readonly TypedLocation[], movedIds: Iterable<number>): TypedLocation[] {
  const moved = new Set(movedIds)
  return rows.filter((r) => r.assetIds.every((id) => moved.has(id)))
}

/** A site as far as matching a string's name reads it. */
export interface NamedSite {
  id: number
  name: string
  client_id?: number | null
  archived_at?: string | null
}

/** The live sites a string already names, as the server compares names
 *  (trimmed, any case). Making a site of it is refused as a taken name for
 *  each one's client, so its row offers to move its assets to the site
 *  itself instead. Names are unique per client, so two clients can each
 *  have one; oldest first. */
export function sitesNamed<S extends NamedSite>(row: TypedLocation, sites: readonly S[]): S[] {
  return sites.filter((s) => !s.archived_at && typedKey(s.name) === row.key).sort((a, b) => a.id - b.id)
}

/** What putting strings inside a place did, in one line. */
export function insideDoneText(made: readonly LocationFromText[], place: string, t: Translate): string {
  const moved = made.reduce((n, m) => n + m.moved_asset_ids.length, 0)
  return t('places-typed-done-inside', { count: moved, place })
}

/** What making a site of a string did, in one line. */
export function siteDoneText(made: SiteFromText, t: Translate): string {
  return t('places-typed-done-site', { count: made.moved_asset_ids.length, site: made.site.name })
}

/** What moving a string's assets to a site that has its name did, in one
 *  line. */
export function moveDoneText(made: SiteFromText, place: string, t: Translate): string {
  return t('places-typed-done-move', { count: made.moved_asset_ids.length, site: place })
}
