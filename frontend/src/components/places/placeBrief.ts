/**
 * Reading a place's brief (`GET /places/sites/{id}/brief` and its location
 * and ticket forms) for the screens: which maps link to offer, and how an
 * approximate pin is put into words.
 */
import type { PlaceBrief } from '@nosdesk/core/types/places'
import { openInMapsUrl } from '@nosdesk/core/utils/mapTiles'
import type { Translate } from './placesModel'

/** The maps link for this device: Apple Maps on Apple hardware, Google Maps
 *  elsewhere. The server builds both (address text for an approximate pin,
 *  coordinates for an exact one), so the choice here is only the app. */
export function mapsHref(brief: PlaceBrief | null | undefined): string | null {
  if (!brief) return null
  const apple = typeof navigator !== 'undefined' && /iPhone|iPad|iPod|Macintosh/.test(navigator.userAgent)
  return (apple ? brief.hand_off.apple_maps : brief.hand_off.google_maps) ?? brief.hand_off.google_maps ?? null
}

/**
 * "Approximate", always with its reason, or null for an exact pin or none.
 * `placeConfirmed === false` is the neighbouring-suburb match, which the
 * brief folds into `approximate`.
 */
export function approximateWords(
  where: PlaceBrief['where'] | null | undefined,
  t: Translate,
  placeConfirmed?: boolean | null,
): string | null {
  if (!where || !where.approximate || where.precision === null) return null
  if (where.precision === 'street') return t('location-map-approximate-street')
  if (where.precision === 'town') {
    return where.city ? t('location-map-approximate-locality', { place: where.city }) : t('location-map-approximate-town')
  }
  return placeConfirmed === false ? t('location-map-approximate-place') : t('location-map-approximate-unknown')
}

/** A pin as a stored place carries it. */
export interface PlacedPoint {
  latitude: number | null
  longitude: number | null
  /** `manual` for a pin set by hand, which is exact. */
  precision: 'manual' | 'house' | 'street' | 'locality' | null
  place_confirmed?: boolean | null
}

/** Whether a pin is anything but exact: set by hand, or a confirmed house
 *  match, is exact; everything else, an unknown precision too, is said to
 *  be approximate (M7). */
export function isApproximate(point: PlacedPoint): boolean {
  if (point.precision === 'manual') return false
  return point.precision !== 'house' || point.place_confirmed === false
}

/**
 * "Approximate", always with its reason, for a place read from its own row
 * (a ticket's copy, a person's address) where no brief is at hand. Null
 * for an exact pin, or none.
 */
export function approximateWordsOf(point: PlacedPoint, city: string | null | undefined, t: Translate): string | null {
  if (point.latitude == null || point.longitude == null || !isApproximate(point)) return null
  if (point.precision === 'street') return t('location-map-approximate-street')
  if (point.precision === 'locality') {
    return city ? t('location-map-approximate-locality', { place: city }) : t('location-map-approximate-town')
  }
  return point.place_confirmed === false ? t('location-map-approximate-place') : t('location-map-approximate-unknown')
}

/**
 * The maps link for a place read from its own row. Coordinates for an exact
 * pin; the address text for an approximate one or one with no pin, so the
 * maps app does its own lookup and never inherits a coarse pin (E16). Null
 * with neither a pin nor an address.
 */
export function mapsHrefOf(point: PlacedPoint, address: string | null | undefined): string | null {
  const apple = typeof navigator !== 'undefined' && /iPhone|iPad|iPod|Macintosh/.test(navigator.userAgent)
  const provider = apple ? 'apple' : 'google'
  const text = address?.trim() ?? ''
  if (point.latitude == null || point.longitude == null) {
    return text ? openInMapsUrl({ lat: 0, lon: 0 }, text, provider, true) : null
  }
  return openInMapsUrl({ lat: point.latitude, lon: point.longitude }, text, provider, isApproximate(point))
}
