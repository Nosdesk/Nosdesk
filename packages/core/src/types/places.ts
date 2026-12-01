// Places: sites, the locations nested inside them, and who to contact at a
// site. The pool rows mirror `backend/sync-models/site*.json`; the REST
// shapes mirror `handlers::places`.

/** How close a pin is: `manual` for one set by hand (exact), else what the
 *  geocoder matched. Anything but `manual` and a confirmed `house` reads as
 *  approximate. */
export type PlacePrecision = 'manual' | 'house' | 'street' | 'locality';

export type SiteStatus = 'planned' | 'active' | 'closed';

/** A site in the sync pool. No notes ever, and no address or coordinates
 *  for a residential site: staff read those over REST. */
export interface SiteRow {
  id: number;
  name: string;
  code: string | null;
  kind: string | null;
  status: SiteStatus;
  residential: boolean;
  /** IANA zone; null means the workspace's. */
  time_zone: string | null;
  has_pin: boolean;
  precision: PlacePrecision | null;
  place_confirmed: boolean | null;
  /** The address as one line; null with no fixed address, or residential. */
  address: string | null;
  latitude: number | null;
  longitude: number | null;
  archived_at: string | null;
  updated_at: string;
}

/** A location inside a site, in the sync pool. No notes. */
export interface SiteLocationRow {
  id: number;
  site_id: number;
  /** Null at the top level of the site. */
  parent_id: number | null;
  name: string;
  kind: string | null;
  /** 1 at the top level, at most 8. */
  depth: number;
  sort_order: number;
  /** A pin set by hand; null reads as the site's. */
  latitude: number | null;
  longitude: number | null;
  archived_at: string | null;
  updated_at: string;
}

/** Someone to contact at a site, in the sync pool (staff only). */
export interface SiteContactRow {
  id: number;
  site_id: number;
  user_uuid: string;
  /** A catalogue key (primary, after_hours, keys, billing) or free text. */
  role: string | null;
  /** 1 first. */
  priority: number;
}

/** A site as the REST routes give it to staff. */
export interface Site {
  id: number;
  name: string;
  code: string | null;
  kind: string | null;
  status: SiteStatus;
  street: string | null;
  city: string | null;
  region: string | null;
  postal_code: string | null;
  country: string | null;
  address: string | null;
  latitude: number | null;
  longitude: number | null;
  has_pin: boolean;
  precision: PlacePrecision | null;
  place_confirmed: boolean | null;
  geocode_source: string | null;
  time_zone: string | null;
  /** Getting in: parking, reception, keys. Staff only. */
  notes: string | null;
  residential: boolean;
  origin_person_uuid: string | null;
  external_ref: string | null;
  source: 'manual' | 'api' | 'import';
  created_at: string;
  created_by: string | null;
  updated_at: string;
  archived_at: string | null;
}

/** A location as the REST routes give it to staff. */
export interface SiteLocation extends SiteLocationRow {
  notes: string | null;
  has_pin: boolean;
  created_at: string;
  created_by: string | null;
}

/** One page of sites by name. */
export interface SitePage {
  sites: Site[];
  next_cursor: string | null;
}

/** A location string assets carry, and how many carry it. */
export interface LocationSuggestion {
  text: string;
  asset_count: number;
}
