// Places: sites, the locations nested inside them, and who to contact at a
// site. The pool rows mirror `backend/sync-models/site*.json`; the REST
// shapes mirror `handlers::places`.

import type { AssetMove, AssetRecord, AssetStandinEntry } from './asset';
import type { WorkflowStateCategory } from './workflow';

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
  /** The client whose site it is (`ClientRow.id`); null for the
   *  workspace's own. Absent from a row cached before clients. */
  client_id?: number | null;
  kind: string | null;
  status: SiteStatus;
  residential: boolean;
  /** A home with a street that doesn't say who lives there. */
  resident_missing?: boolean;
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
  /** The client whose site it is; null for the workspace's own. */
  client_id?: number | null;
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

/** What a ticket's place was chosen from. */
export type TicketPlaceOrigin = 'site' | 'person_address' | 'typed' | 'pin';

/** A ticket's place in the sync pool (staff only), keyed by `ticket_id`.
 *  Ids and flags only: the copied address, pin and name path come over
 *  REST (`TicketPlace`). */
export interface TicketPlaceRow {
  ticket_id: number;
  /** The linked site; null for an unnamed address. */
  site_id: number | null;
  location_id: number | null;
  origin: TicketPlaceOrigin;
  /** Someone's home. */
  residential: boolean;
  has_point: boolean;
  precision: PlacePrecision | null;
  updated_at: string;
}

/** A ticket's place as the REST route gives it to staff: the link, the copy
 *  of the address and pin as they were chosen, and `site_moved` while the
 *  ticket is open and its site has since moved (the card offers Update or
 *  Keep). */
export interface TicketPlace extends TicketPlaceRow {
  /** The name path as chosen ("Head office › Level 2 › Studio B"); null
   *  for an unnamed address. */
  label: string | null;
  street: string | null;
  city: string | null;
  region: string | null;
  postal_code: string | null;
  country: string | null;
  /** The copied address as one line. */
  address: string | null;
  latitude: number | null;
  longitude: number | null;
  place_confirmed: boolean | null;
  geocode_source: string | null;
  /** Matches other jobs at this address (`addressHash` on the ticket list). */
  address_hash: string | null;
  /** The copied person's address type. */
  origin_type: 'work' | 'home' | 'other' | null;
  origin_person_uuid: string | null;
  site_moved: { at: string } | null;
  created_by: string | null;
  created_at: string;
}

/** A site the card suggests for a ticket with no place, as choosing it
 *  would copy it: where the requester works, or their client's only
 *  active site. */
export interface SuggestedSite {
  kind: 'work_site' | 'client_site';
  site_id: number;
  location_id: number | null;
  /** The name path ("Acme Depot › Workshop"). */
  label: string | null;
  street: string | null;
  city: string | null;
  region: string | null;
  postal_code: string | null;
  country: string | null;
  address: string | null;
  latitude: number | null;
  longitude: number | null;
  has_point: boolean;
  precision: PlacePrecision | null;
  place_confirmed: boolean | null;
  residential: boolean;
  /** The site's client, to say whose site it is. */
  client: { id: number; name: string } | null;
}

/** What the card suggests for a ticket with no place
 *  (`GET /tickets/{id}/place/suggestion`). `own_address`: the requester
 *  has no client and no work site, so the card offers their own address,
 *  read under the contact rule. */
export type TicketPlaceSuggestion =
  | SuggestedSite
  | { kind: 'own_address'; person_uuid: string }
  | { kind: 'none' };

// ---- Map pins (`repository::places::pins`) -----------------------------------

/** A site's pin on a map of the workspace. Staff only. */
export interface SiteMapPin {
  id: number;
  name: string;
  client_id: number | null;
  latitude: number;
  longitude: number;
  precision: PlacePrecision | null;
  place_confirmed: boolean | null;
  address: string | null;
  city: string | null;
  residential: boolean;
  /** Metres from the point asked about; `nearby` only. */
  distance_m?: number;
}

/** A location's own pin. */
export interface LocationMapPin {
  id: number;
  site_id: number;
  name: string;
  latitude: number;
  longitude: number;
}

/** The open jobs at one place: a site, an unnamed address or a dropped pin.
 *  An unnamed address is personal location, so it is read here, over REST,
 *  and never from the sync pool. */
export interface JobMapPin {
  /** `site:{id}`, `address:{hash}` or `ticket:{id}`: one per place. */
  key: string;
  site_id: number | null;
  address_hash: string | null;
  /** Null until the address has been placed, or with the pin unknown. */
  latitude: number | null;
  longitude: number | null;
  precision: PlacePrecision | null;
  place_confirmed: boolean | null;
  address: string | null;
  street: string | null;
  city: string | null;
  residential: boolean;
  /** The jobs here, lowest ticket first. */
  jobs: { ticket_id: number; location_id: number | null }[];
  /** Metres from the point asked about; `nearby` only. */
  distance_m?: number;
}

export type MapPinLayer = 'sites' | 'locations' | 'jobs' | 'suggested';

/** `GET /api/places/pins`. */
export interface MapPins {
  sites: SiteMapPin[];
  locations: LocationMapPin[];
  jobs: JobMapPin[];
  /** Where each open job with no place might be, when asked for. None of it
   *  is saved: say "Suggested" beside each. */
  suggested?: JobMapPin[];
  /** A layer held more than the server reads at once: ask for a smaller box. */
  truncated: boolean;
}

/** `GET /api/places/nearby`: nearest first. */
export interface NearbyPlaces {
  sites: SiteMapPin[];
  jobs: JobMapPin[];
}

// ---- Briefs and timelines (`handlers::place_brief`) -------------------------

/** How close a pin is, in a word: `exact` for a pin set by hand or a
 *  confirmed house match; anything else is said to be approximate. */
export type PlaceBriefPrecision = 'exact' | 'street' | 'town' | 'approximate';

/** What a brief is missing; the client words each. */
export type PlaceBriefGap =
  | 'no_place'
  | 'no_address'
  | 'no_pin'
  | 'no_pack'
  | 'archived'
  | 'site_moved';

export interface PlaceBriefPerson {
  uuid: string;
  name: string | null;
}

export interface PlaceBriefState {
  id: number;
  name: string;
  category: WorkflowStateCategory;
}

/** The job a ticket's brief is asked through. Everything but `id` is null
 *  for a credential that can't read tickets. */
export interface PlaceBriefTicket {
  id: number;
  number: number | null;
  title: string | null;
  state: PlaceBriefState | null;
  closed: boolean | null;
  requester: PlaceBriefPerson | null;
  assignee: PlaceBriefPerson | null;
  start_date: string | null;
  /** `HH:MM:SS`. */
  start_time: string | null;
  due_date: string | null;
  due_time: string | null;
}

/** One shape for a site, a location inside one, and a ticket's place: what
 *  the Places pane, the phone and the MCP tools read. Staff only. No part
 *  says how far away a place is or how long it takes to get there. */
export interface PlaceBrief {
  subject: { kind: 'site' | 'location' | 'ticket'; id: number };
  identity: {
    /** The name path; for a ticket, as chosen. Null for an unnamed address. */
    label: string | null;
    site: {
      id: number;
      name: string;
      code: string | null;
      kind: string | null;
      status: SiteStatus;
      residential: boolean;
      archived: boolean;
    } | null;
    location: { id: number; name: string; kind: string | null; archived: boolean } | null;
    /** Whose place it is; null until clients exist. */
    client: { id: number; name: string } | null;
    ticket: PlaceBriefTicket | null;
  };
  where: {
    address: string | null;
    street: string | null;
    city: string | null;
    region: string | null;
    postal_code: string | null;
    country: string | null;
    latitude: number | null;
    longitude: number | null;
    /** Null with no pin. */
    precision: PlaceBriefPrecision | null;
    pin_by_hand: boolean;
    /** Anything but exact: said, not left to a map. */
    approximate: boolean;
    /** IANA; null means the workspace's. */
    time_zone: string | null;
    residential: boolean;
  };
  /** The site's notes, then each location's on the way in. */
  getting_in: {
    notes: { place: 'site' | 'location'; id: number; name: string; text: string }[];
  };
  here_now: {
    counts: { assets: number; open_tickets: number; standins: number };
    /** Up to five, by location. Names are null for a credential that can't
     *  read assets. */
    assets: {
      id: number;
      name: string | null;
      asset_tag: string | null;
      status: string | null;
      location_id: number | null;
      /** Where inside the site, by name. */
      location: string | null;
    }[];
    /** Up to five, newest first; on a ticket's brief, the others. */
    open_tickets: {
      id: number;
      number: number | null;
      title: string | null;
      state: PlaceBriefState | null;
      assignee: PlaceBriefPerson | null;
      created_at: string | null;
      location_id: number | null;
    }[];
    /** Live stand-ins, newest first. Names are null for a credential that
     *  can't read assets, except a described item's line. */
    standins: {
      id: number;
      original_asset_id: number;
      original: string | null;
      original_asset_tag: string | null;
      standin_asset_id: number | null;
      /** The stand-in's name, or the described item's line. */
      label: string | null;
      described: boolean;
      location_id: number | null;
      /** Where inside the site, by name. */
      location: string | null;
      since: string;
      ticket_id: number | null;
    }[];
  };
  before: {
    /** The job here closed last; on a ticket's brief, another one. */
    last_visit: {
      id: number;
      number: number | null;
      title: string | null;
      state: PlaceBriefState | null;
      closed_at: string | null;
      outcome: string | null;
    } | null;
    /** Every job here, open or closed; on a ticket's brief, the others. */
    jobs: number;
    /** The place's last five timeline entries. */
    recent: PlaceTimelineEntry[];
  };
  /** Links to send, never to read aloud. Pages are app routes. */
  hand_off: {
    apple_maps: string | null;
    google_maps: string | null;
    place_page: string | null;
    ticket_page: string | null;
  };
  gaps: PlaceBriefGap[];
}

/** Where a place's timeline entry comes from. `record` is staff only and
 *  `edit` reaches readers of the audit log. */
export type PlaceTimelineSource = 'move' | 'record' | 'ticket' | 'marker' | 'edit' | 'standin';

/** A field an edit changed. Values are never carried. */
export type PlaceEditChange =
  | 'name'
  | 'code'
  | 'kind'
  | 'status'
  | 'address'
  | 'pin'
  | 'time_zone'
  | 'notes'
  | 'residential'
  | 'external_ref'
  | 'parent'
  | 'archived'
  | 'restored';

/** The asset an entry is about: its id alone for a credential that can't
 *  read assets. */
export interface PlaceTimelineAsset {
  id: number;
  name?: string;
  asset_tag?: string | null;
}

/** A ticket placed here: its id and where for a credential that can't read
 *  tickets. */
export interface PlaceTimelineTicket {
  id: number;
  number?: number;
  title?: string;
  state?: PlaceBriefState | null;
  created_at?: string;
  closed_at?: string | null;
  place: { site_id: number | null; location_id: number | null; label: string | null };
}

interface PlaceTimelineEntryBase {
  /** Unique within the timeline. */
  key: string;
  /** The asset a move or record is about. */
  asset_id: number | null;
  /** The day it happened, in the workspace timezone. */
  day: string;
  at: string | null;
  recorded_at: string | null;
  recorded_by: string | null;
  actor_uuid: string | null;
}

/** One entry of a place's timeline, in the asset timeline's envelope. */
export type PlaceTimelineEntry = PlaceTimelineEntryBase &
  (
    | {
        source: 'move';
        kind: 'in' | 'out' | 'within';
        data: AssetMove & { asset: PlaceTimelineAsset };
      }
    | {
        source: 'record';
        data: (AssetRecord | { id: number; asset_id: number }) & { asset: PlaceTimelineAsset };
      }
    | { source: 'ticket'; data: PlaceTimelineTicket }
    | { source: 'marker'; kind: 'added'; data: { location_id: number | null; name: string } }
    | { source: 'edit'; data: { location_id: number | null; changes: PlaceEditChange[] } }
    | { source: 'standin'; kind: 'started' | 'ended'; data: AssetStandinEntry }
  );

/** A page of a place's timeline, newest first. */
export interface PlaceTimelinePage {
  entries: PlaceTimelineEntry[];
  /** Pass as `before` for the next page; null on the last. */
  next_cursor: string | null;
  /** With edits: the audit log's retention horizon. */
  edit_history_from?: string;
}
