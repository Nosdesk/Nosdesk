/**
 * The places this person picked lately, and the country they last searched
 * addresses in, kept on the device per workspace.
 *
 * Only a site's and a location's ids are kept. An address or a pin never is:
 * a home address left in a browser's storage would outlive the erasure of
 * the person it belongs to.
 */
import { activeWorkspaceSlug } from '@/services/activeWorkspace'
import type { RecentPlace } from './pickerModel'

const PREFIX = 'nosdesk.places.'
const KEEP = 8

function key(part: 'recent' | 'country'): string {
  return `${PREFIX}${part}.${activeWorkspaceSlug() ?? 'host'}`
}

function read(k: string): string | null {
  try {
    return localStorage.getItem(k)
  } catch {
    return null
  }
}

function write(k: string, value: string): void {
  try {
    localStorage.setItem(k, value)
  } catch {
    // Storage is full or refused: recents are a convenience.
  }
}

export function readRecentPlaces(): RecentPlace[] {
  const raw = read(key('recent'))
  if (!raw) return []
  try {
    const list: unknown = JSON.parse(raw)
    if (!Array.isArray(list)) return []
    return list
      .filter(
        (r): r is RecentPlace =>
          !!r &&
          Number.isInteger((r as RecentPlace).siteId) &&
          ((r as RecentPlace).locationId === null || Number.isInteger((r as RecentPlace).locationId)),
      )
      .map((r) => ({ siteId: r.siteId, locationId: r.locationId }))
  } catch {
    return []
  }
}

/** Put a picked site or location at the head of the list. */
export function rememberPlace(siteId: number, locationId: number | null): void {
  const rest = readRecentPlaces().filter((r) => r.siteId !== siteId || r.locationId !== locationId)
  write(key('recent'), JSON.stringify([{ siteId, locationId }, ...rest].slice(0, KEEP)))
}

/** The country an address search last ran in, as an ISO code. */
export function readSearchCountry(): string | null {
  const code = read(key('country'))
  return code && /^[A-Za-z]{2}$/.test(code) ? code.toUpperCase() : null
}

export function rememberSearchCountry(code: string): void {
  write(key('country'), code.toUpperCase())
}

/** Every workspace's list, when the person signs out or switches. */
export function clearRecentPlaces(): void {
  try {
    for (let i = localStorage.length - 1; i >= 0; i--) {
      const k = localStorage.key(i)
      if (k?.startsWith(PREFIX)) localStorage.removeItem(k)
    }
  } catch {
    // Nothing to clear.
  }
}
