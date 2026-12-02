/**
 * Reading a place's brief (`GET /places/sites/{id}/brief` and its location
 * and ticket forms) for the screens: which maps link to offer, and how an
 * approximate pin is put into words.
 */
import type { PlaceBrief } from '@nosdesk/core/types/places'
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
