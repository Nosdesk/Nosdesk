/**
 * What every map credits, and where. One copy, read by the credit in the
 * map's corner and by the credits page it links to.
 *
 * The credits are legal wording and stay in English (M8). They follow
 * OpenStreetMap's attribution guidelines (OSMF wiki, revision 14786): the
 * credit names OpenStreetMap and links to its copyright page, and the credits
 * page says the data is available under the Open Database License. Other
 * sources are credited beside OpenStreetMap, never as its source.
 */

export const OSM_CREDIT = 'OpenStreetMap contributors'
export const OSM_COPYRIGHT_URL = 'https://www.openstreetmap.org/copyright'
export const ODBL_URL = 'https://opendatacommons.org/licenses/odbl/1-0/'

export const PROTOMAPS_CREDIT = 'Protomaps'
export const PROTOMAPS_URL = 'https://protomaps.com'

/** The landcover layer, drawn while the map is zoomed out. */
export const ESA_CREDIT =
  '© ESA WorldCover project 2020 / Contains modified Copernicus Sentinel data (2020) processed by ESA WorldCover consortium'
export const ESA_WORLDCOVER_URL = 'https://esa-worldcover.org'
export const CC_BY_4_URL = 'https://creativecommons.org/licenses/by/4.0/'

export const NATURAL_EARTH_URL = 'https://www.naturalearthdata.com'

/** What draws the tiles: WoopWoop's tile renderer, from the vector archive
 *  to SVG. */
export const RENDERER_NAME = 'WoopWoop tiles'
export const RENDERER_URL = 'https://github.com/Nosdesk/woopwoop'
export const RENDERER_LICENCE = 'Apache License 2.0'
export const APACHE_2_URL = 'https://www.apache.org/licenses/LICENSE-2.0'

/** Nosdesk's own tile host. Its privacy policy covers requests to it, and
 *  nothing else. */
export const NOSDESK_TILE_ORIGIN = 'https://maps.nosdesk.com'
export const NOSDESK_PRIVACY_URL = 'https://nosdesk.com/privacy'

/** Whether `base` is on Nosdesk's own tile host. */
export function isNosdeskTileHost(base: string | null | undefined): boolean {
  if (!base) return false
  try {
    return new URL(base).origin === NOSDESK_TILE_ORIGIN
  } catch {
    return false
  }
}

/** The host of a tile base, for a line that names it. */
export function tileHost(base: string): string {
  try {
    return new URL(base).host
  } catch {
    return base
  }
}

export interface NoticePart {
  text: string
  /** Set when the part is a web address, to link it. */
  href?: string
}

/** A pack's notice as text and links: its web addresses become links, minus
 *  any full stop or comma after them. Nothing else in the notice is read as
 *  markup. */
export function noticeParts(notice: string): NoticePart[] {
  const parts: NoticePart[] = []
  let at = 0
  for (const match of notice.matchAll(/https?:\/\/[^\s<>"]+/g)) {
    const url = match[0].replace(/[.,;:)]+$/, '')
    const start = match.index ?? 0
    if (start > at) parts.push({ text: notice.slice(at, start) })
    parts.push({ text: url, href: url })
    at = start + url.length
  }
  if (at < notice.length) parts.push({ text: notice.slice(at) })
  return parts
}
