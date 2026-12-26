import type { GeocodePrecision, LatLon } from '@nosdesk/core/utils/mapTiles'

/** One pin on a <LocationMap>. */
export interface MapPin extends LatLon {
  id: string
  /** The pin's accessible name: the address or the site's name. */
  label: string
  /** How close the point is to the address. `null` reads as approximate. */
  precision: GeocodePrecision | null
  /** False when the geocoder matched a neighbouring suburb. */
  placeConfirmed?: boolean | null
  /** The address as text. Open in Maps sends it for an approximate pin,
   *  so the maps app does its own lookup; without it, the coordinates go. */
  address?: string | null
  /** The town, for "Approximate: somewhere in Windsor" on a town match. */
  locality?: string | null
  /** `manual` for a pin someone placed, which is always exact. */
  source?: string | null
  /** A number drawn inside the mark: a job's place in the day on My day.
   *  It's an order, not a route, and a numbered pin never joins a cluster. */
  order?: number | null
  /** Where a job might be, not a saved place: drawn dashed, and its name
   *  says so. */
  suggested?: boolean
  /** The person can drag this pin, or move it with the arrow keys. */
  draggable?: boolean
}
