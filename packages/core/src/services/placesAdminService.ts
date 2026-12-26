// Maps and address search as this server and workspace have them, and what
// they credit (location 1.2, P21):
//
// - `GET /api/location/credits` (agents and up): the tile host and every
//   address pack searched, each with its notice. The credits page reads it.
// - `GET /api/admin/places` (workspace admins): Admin > Places.
// - `POST /api/admin/places/backfill/retry` (workspace admins): search again
//   what the packs couldn't place.
//
// Both reads answer with location off too, saying so.
import apiClient from '../apiClient';

/** A licence, named and linked as the credits page shows it. Legal wording,
 *  in English. */
export interface PackLicence {
  name: string;
  url: string | null;
}

/** An address pack this server searches. */
export interface LocationPack {
  file: string;
  /** ISO 3166 alpha-2. */
  country: string;
  /** The data it was built from, which is its version ("G-NAF August 2026"). */
  source: string;
  addresses: number;
  /** Empty for a pack Nosdesk doesn't build; its notice names them. */
  licences: PackLicence[];
  /** Where every source is listed, when the notice names only the main ones. */
  sources_url: string | null;
  /** Null only for a pack with no notice beside it that Nosdesk doesn't build. */
  notice: string | null;
  /** `file`: the notice beside the pack. `built_in`: Nosdesk's copy. */
  notice_from: 'file' | 'built_in' | null;
}

/** Where map tiles come from, while location is on. */
export interface MapTilesInfo {
  /** Null when tiles are off (a blank `TILE_BASE`). */
  base: string | null;
  archive_version: string;
  /** Nosdesk's own tile host, which its privacy policy covers. */
  nosdesk_host: boolean;
}

export interface LocationCredits {
  location_enabled: boolean;
  tiles: MapTilesInfo | null;
  packs: LocationPack[];
}

export interface PinCounts {
  total: number;
  placed: number;
  waiting: number;
  not_found: number;
}

/** How far the workspace's map has placed its addresses, sites and open jobs. */
export interface PlacesBackfill {
  maps_on: boolean;
  /** Packs are loaded. */
  geocoding: boolean;
  addresses: PinCounts;
  sites: PinCounts;
  open_tickets: PinCounts;
  walking: boolean;
  walked_at: string | null;
}

export interface DefaultCountry {
  code: string;
  /** `regional`: the country in the workspace's regional settings.
   *  `locale`: the region of its language, once those are confirmed.
   *  `only_country`: the one country this server has packs for. */
  from: 'regional' | 'locale' | 'only_country';
  /** This server has packs for it. */
  covered: boolean;
}

export interface SkippedPack {
  file: string;
  reason: 'unreviewed' | 'unreadable';
}

export interface AdminPlaces {
  location_enabled: boolean;
  tiles: MapTilesInfo | null;
  packs_folder: 'unset' | 'unreadable' | 'read' | null;
  packs: LocationPack[];
  skipped: SkippedPack[];
  default_country: DefaultCountry | null;
  backfill: PlacesBackfill | null;
}

export interface RetryBackfillResult {
  /** How many places will be searched again. */
  retried: number;
  places: AdminPlaces;
}

export const placesAdminService = {
  async getCredits(): Promise<LocationCredits> {
    const { data } = await apiClient.get<LocationCredits>('/location/credits');
    return data;
  },

  async getAdmin(): Promise<AdminPlaces> {
    const { data } = await apiClient.get<AdminPlaces>('/admin/places');
    return data;
  },

  async retryBackfill(): Promise<RetryBackfillResult> {
    const { data } = await apiClient.post<RetryBackfillResult>('/admin/places/backfill/retry');
    return data;
  },
};
