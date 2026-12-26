// Places over REST (`/api/places`, and a ticket's place under
// `/api/tickets/{id}/place`). Sites, their locations and contacts, and the ids
// of a ticket's place, also reach the sync pool; these routes carry what the
// pool leaves out (notes, residential addresses, a ticket's copied address)
// and the writes.
import apiClient from '../apiClient';
import { fileNameFromDisposition } from '../utils/contentDisposition';
import { withJsonError } from './importService';
import type {
  LocationSuggestion,
  MapPinLayer,
  MapPins,
  NearbyPlaces,
  PlaceBrief,
  PlaceTimelinePage,
  PlaceTimelineSource,
  Site,
  SiteContactRow,
  SiteLocation,
  SitePage,
  SiteStatus,
  TicketPlace,
  TicketPlaceSuggestion,
} from '../types/places';

/** Pinia Colada cache keys. */
export const placesKeys = {
  site: (id: number) => ['places', 'site', id] as const,
  locations: (siteId: number) => ['places', 'site', siteId, 'locations'] as const,
  contacts: (siteId: number) => ['places', 'site', siteId, 'contacts'] as const,
  suggestions: ['places', 'location-suggestions'] as const,
  /** Invalidate on any `ticket_place` action for the ticket. */
  ticketPlace: (ticketId: number) => ['places', 'ticket', ticketId] as const,
  siteBrief: (siteId: number) => ['places', 'site', siteId, 'brief'] as const,
  locationBrief: (locationId: number) => ['places', 'location', locationId, 'brief'] as const,
  ticketPlaceBrief: (ticketId: number) => ['places', 'ticket', ticketId, 'brief'] as const,
  /** What the card suggests while the ticket has no place. */
  ticketPlaceSuggestion: (ticketId: number) => ['places', 'ticket', ticketId, 'suggestion'] as const,
  /** What the workspace's maps draw (pinned sites, locations and where
   *  every open job is): one read for Places, My day and the lists. */
  mapPins: ['places', 'pins'] as const,
  siteTimeline: (siteId: number, filter?: PlaceTimelineParams) =>
    ['places', 'site', siteId, 'timeline', filter ?? {}] as const,
  locationTimeline: (locationId: number, filter?: PlaceTimelineParams) =>
    ['places', 'location', locationId, 'timeline', filter ?? {}] as const,
};

/** What a page of a place's timeline asks for. */
export interface PlaceTimelineParams {
  /** All when absent. */
  sources?: PlaceTimelineSource[];
  /** Entries on or after this day (`YYYY-MM-DD`). */
  from?: string;
  /** Entries on or before this day. */
  to?: string;
  /** The `next_cursor` of the page before. */
  before?: string;
  /** 1 to 200; 100 by default. */
  limit?: number;
}

function timelineQuery(params: PlaceTimelineParams) {
  return {
    ...params,
    sources: params.sources?.join(','),
  };
}

/** What a map asks for. */
export interface MapPinsParams {
  /** Only what has a pin inside this box. */
  bbox?: { west: number; south: number; east: number; north: number };
  layers?: MapPinLayer[];
  /** A client's places and tickets; `null` for the workspace's own. */
  client?: number | null;
}

/** An address split into parts. */
export interface AddressPartsBody {
  street?: string | null;
  city?: string | null;
  region?: string | null;
  postal_code?: string | null;
  country?: string | null;
}

/** An address search candidate, as `POST /api/location/search` returns it. */
export interface CandidateBody {
  position: { lat: number; lon: number };
  precision: 'house' | 'street' | 'locality';
  source: string;
  place_confirmed: boolean;
  locality?: string;
  postcode?: string;
  region?: string;
  country?: string;
}

/** What a ticket's place is chosen from: one of a site (or a location in
 *  it), a person's address (copied on a tap), an address typed (with a pin
 *  dropped for it, or the search candidate it was found as) or a pin. */
export type TicketPlaceBody = (
  | { site_id?: number; location_id?: number }
  | { address_id: number }
  | { address: AddressPartsBody; pin?: { latitude: number; longitude: number } }
  | { address?: AddressPartsBody; candidate: CandidateBody }
  | { pin: { latitude: number; longitude: number } }
) & {
  /** Someone's home, when the source's answer is wrong. */
  residential?: boolean;
};

export interface SiteListParams {
  /** Part of a name, code or town. */
  q?: string;
  /** One client's sites, or `none` for the workspace's own. */
  client?: number | 'none';
  status?: SiteStatus;
  kind?: string;
  has_pin?: boolean;
  /** `west,south,east,north` in degrees. */
  bbox?: string;
  include_archived?: boolean;
  cursor?: string;
  limit?: number;
}

export interface SiteBody {
  name: string;
  code?: string | null;
  kind?: string | null;
  status?: SiteStatus;
  street?: string | null;
  city?: string | null;
  region?: string | null;
  postal_code?: string | null;
  country?: string | null;
  time_zone?: string | null;
  notes?: string | null;
  residential?: boolean;
  /** Whose address the site is made from; at a home, who lives there. */
  origin_person_uuid?: string | null;
  external_ref?: string | null;
  /** The client whose site it is; null for the workspace's own. */
  client_id?: number | null;
}

/** A field left out keeps its value; `null` clears one that may be empty. */
export type SiteEdit = Partial<SiteBody>;

export interface LocationBody {
  name: string;
  parent_id?: number | null;
  kind?: string | null;
  sort_order?: number;
  latitude?: number | null;
  longitude?: number | null;
  notes?: string | null;
}

/** `parent_id: null` moves the location to the top of its site. */
export interface LocationEdit {
  parent_id?: number | null;
  name?: string;
  kind?: string | null;
  sort_order?: number;
  notes?: string | null;
}

export interface ContactBody {
  user_uuid: string;
  role?: string | null;
  priority?: number;
}

export type PlacedLocation = SiteLocation & { created: boolean };

export interface LocationFromText {
  text: string;
  location: SiteLocation;
  created: boolean;
  /** The assets whose location text is this string. */
  asset_ids: number[];
  /** Those moved into the location, with `moveAssets`: every one that was
   *  at no site yet. */
  moved_asset_ids: number[];
}

/** A site made from a string assets carry, as `POST
 *  /api/places/sites/from-text` takes it: named from the string unless
 *  `name` says otherwise, with an address and a pin as a new site takes
 *  them. */
export interface SiteFromTextBody {
  text: string;
  name?: string | null;
  street?: string | null;
  city?: string | null;
  region?: string | null;
  postal_code?: string | null;
  country?: string | null;
  residential?: boolean;
  client_id?: number | null;
  /** A pin set by hand. */
  pin?: { latitude: number; longitude: number } | null;
  /** Move the assets carrying the string to the site, as their usual
   *  place. Those already at a site stay where they are. */
  move_assets?: boolean;
}

export interface SiteFromText {
  text: string;
  site: Site;
  /** The assets whose location text is the string. */
  asset_ids: number[];
  /** Those moved to the site, with `move_assets`: every one that was at no
   *  site yet. */
  moved_asset_ids: number[];
}

export const placesService = {
  async listSites(params: SiteListParams = {}): Promise<SitePage> {
    const { data } = await apiClient.get<SitePage>('/places/sites', { params });
    return data;
  },

  async getSite(id: number): Promise<Site> {
    const { data } = await apiClient.get<Site>(`/places/sites/${id}`);
    return data;
  },

  async createSite(body: SiteBody): Promise<Site> {
    const { data } = await apiClient.post<Site>('/places/sites', body);
    return data;
  },

  async updateSite(id: number, edit: SiteEdit): Promise<Site> {
    const { data } = await apiClient.patch<Site>(`/places/sites/${id}`, edit);
    return data;
  },

  async archiveSite(id: number): Promise<Site> {
    const { data } = await apiClient.post<Site>(`/places/sites/${id}/archive`);
    return data;
  },

  async restoreSite(id: number): Promise<Site> {
    const { data } = await apiClient.post<Site>(`/places/sites/${id}/restore`);
    return data;
  },

  /** A pin set by hand: exact, kept until the address text changes. */
  async setSitePin(id: number, latitude: number, longitude: number): Promise<Site> {
    const { data } = await apiClient.put<Site>(`/places/sites/${id}/pin`, { latitude, longitude });
    return data;
  },

  async clearSitePin(id: number): Promise<Site> {
    const { data } = await apiClient.delete<Site>(`/places/sites/${id}/pin`);
    return data;
  },

  /** The site's locations in outline order. */
  async listLocations(siteId: number, includeArchived = false): Promise<SiteLocation[]> {
    const { data } = await apiClient.get<{ locations: SiteLocation[] }>(
      `/places/sites/${siteId}/locations`,
      { params: { include_archived: includeArchived } },
    );
    return data.locations;
  },

  async createLocation(siteId: number, body: LocationBody): Promise<SiteLocation> {
    const { data } = await apiClient.post<SiteLocation>(`/places/sites/${siteId}/locations`, body);
    return data;
  },

  /** Many locations from one per line, indented to nest. A name already at
   *  its place in the tree is reused (`created: false`). */
  async createLocationsFromOutline(
    siteId: number,
    text: string,
    parentId: number | null = null,
  ): Promise<PlacedLocation[]> {
    const { data } = await apiClient.post<{ locations: PlacedLocation[] }>(
      `/places/sites/${siteId}/locations`,
      { text, parent_id: parentId },
    );
    return data.locations;
  },

  async updateLocation(id: number, edit: LocationEdit): Promise<SiteLocation> {
    const { data } = await apiClient.patch<SiteLocation>(`/places/locations/${id}`, edit);
    return data;
  },

  /** Deletes the location and the ones inside it; answers their ids. */
  async deleteLocation(id: number): Promise<number[]> {
    const { data } = await apiClient.delete<{ deleted: number[] }>(`/places/locations/${id}`);
    return data.deleted;
  },

  /** A location's own pin; `null` clears it so it reads as the site's. */
  async setLocationPin(
    id: number,
    pin: { latitude: number; longitude: number } | null,
  ): Promise<SiteLocation> {
    const { data } = await apiClient.put<SiteLocation>(
      `/places/locations/${id}/pin`,
      pin ?? { latitude: null, longitude: null },
    );
    return data;
  },

  async listContacts(siteId: number): Promise<SiteContactRow[]> {
    const { data } = await apiClient.get<{ contacts: SiteContactRow[] }>(
      `/places/sites/${siteId}/contacts`,
    );
    return data.contacts;
  },

  /** The site's whole contact list, in order. */
  async replaceContacts(siteId: number, contacts: ContactBody[]): Promise<SiteContactRow[]> {
    const { data } = await apiClient.put<{ contacts: SiteContactRow[] }>(
      `/places/sites/${siteId}/contacts`,
      { contacts },
    );
    return data.contacts;
  },

  /** The location strings assets carry, with how many carry each. */
  async locationSuggestions(): Promise<LocationSuggestion[]> {
    const { data } = await apiClient.get<{ suggestions: LocationSuggestion[] }>(
      '/places/location-suggestions',
    );
    return data.suggestions;
  },

  /** A location of the site for each string. With `moveAssets`, the assets
   *  carrying each string that are at no site yet move into its location,
   *  as their usual place too. */
  async locationsFromText(
    siteId: number,
    texts: string[],
    parentId: number | null = null,
    moveAssets = false,
  ): Promise<LocationFromText[]> {
    const { data } = await apiClient.post<{ locations: LocationFromText[] }>(
      `/places/sites/${siteId}/locations/from-text`,
      { texts, parent_id: parentId, move_assets: moveAssets },
    );
    return data.locations;
  },

  /** Every site as CSV, archived ones marked, in the sites import's
   *  columns: what Import reads back as unchanged. Staff only. */
  async exportSites(): Promise<{ blob: Blob; filename: string }> {
    const response = await withJsonError(() =>
      apiClient.get<Blob>('/places/sites/export', { responseType: 'blob' }),
    );
    return {
      blob: response.data,
      filename:
        fileNameFromDisposition(response.headers['content-disposition'] as string | undefined) ??
        'sites.csv',
    };
  },

  /** A site made from a string assets carry and, with `move_assets`, its
   *  assets moved there, in one transaction: a refusal leaves no site. */
  async siteFromText(body: SiteFromTextBody): Promise<SiteFromText> {
    const { data } = await apiClient.post<SiteFromText>('/places/sites/from-text', body);
    return data;
  },

  /** Move the assets at no site carrying `text` to the site `siteId`
   *  itself, as their usual place: a string that already names a site,
   *  which `siteFromText` refuses as a taken name. Always moves, so it
   *  needs a credential that may move assets. */
  async textToSite(siteId: number, text: string): Promise<SiteFromText> {
    const { data } = await apiClient.post<SiteFromText>(`/places/sites/${siteId}/from-text`, { text });
    return data;
  },

  /** A ticket's place; null when it has none. */
  async getTicketPlace(ticketId: number): Promise<TicketPlace | null> {
    try {
      const { data } = await apiClient.get<TicketPlace>(`/tickets/${ticketId}/place`);
      return data;
    } catch (e) {
      if ((e as { response?: { status?: number } }).response?.status === 404) return null;
      throw e;
    }
  },

  async setTicketPlace(ticketId: number, body: TicketPlaceBody): Promise<TicketPlace> {
    const { data } = await apiClient.put<TicketPlace>(`/tickets/${ticketId}/place`, body);
    return data;
  },

  async clearTicketPlace(ticketId: number): Promise<void> {
    await apiClient.delete(`/tickets/${ticketId}/place`);
  },

  /** Copy the linked site again: the Update answer to `site_moved`. */
  async refreshTicketPlace(ticketId: number): Promise<TicketPlace> {
    const { data } = await apiClient.post<TicketPlace>(`/tickets/${ticketId}/place/refresh`);
    return data;
  },

  /** Leave the copy as it is: the Keep answer to `site_moved`, which then
   *  stops asking every agent until the site moves again. */
  async keepTicketPlace(ticketId: number): Promise<TicketPlace> {
    const { data } = await apiClient.post<TicketPlace>(`/tickets/${ticketId}/place/keep`);
    return data;
  },

  /** Mark a place that isn't a site's as someone's home, or clear the
   *  marker ("this is a business"). The copy stays as it is. */
  async markTicketPlace(ticketId: number, residential: boolean): Promise<TicketPlace> {
    const { data } = await apiClient.patch<TicketPlace>(`/tickets/${ticketId}/place`, { residential });
    return data;
  },

  /** What the card suggests while the ticket has no place: where the
   *  requester works, else their client's only site, else their own
   *  address when they have no client. Read live; nothing is stored. */
  async ticketPlaceSuggestion(ticketId: number): Promise<TicketPlaceSuggestion> {
    const { data } = await apiClient.get<TicketPlaceSuggestion>(`/tickets/${ticketId}/place/suggestion`);
    return data;
  },

  /**
   * What a map of the workspace draws: pinned sites, locations with a pin
   * of their own, and open jobs grouped by place. Sites and jobs unless
   * `layers` says otherwise. With no `bbox` the jobs layer answers every
   * open job's place, pinned or not, so lists read their towns from it.
   * Staff only: anyone else is answered with every layer empty.
   */
  async pins(params: MapPinsParams = {}): Promise<MapPins> {
    const { data } = await apiClient.get<MapPins>('/places/pins', {
      params: {
        bbox: params.bbox ? [params.bbox.west, params.bbox.south, params.bbox.east, params.bbox.north].join(',') : undefined,
        layers: params.layers?.join(','),
        client: params.client === null ? 'none' : params.client,
      },
    });
    return data;
  },

  /** The pinned sites and the unnamed places with open jobs nearest a
   *  point, nearest first. Staff only. */
  async nearby(lat: number, lon: number, limit?: number): Promise<NearbyPlaces> {
    const { data } = await apiClient.get<NearbyPlaces>('/places/nearby', { params: { lat, lon, limit } });
    return data;
  },

  /** Where the site is, how to get in, what is here and what happened. */
  async siteBrief(siteId: number): Promise<PlaceBrief> {
    const { data } = await apiClient.get<PlaceBrief>(`/places/sites/${siteId}/brief`);
    return data;
  },

  /** The site's brief, narrowed to a location and the ones inside it. */
  async locationBrief(locationId: number): Promise<PlaceBrief> {
    const { data } = await apiClient.get<PlaceBrief>(`/places/locations/${locationId}/brief`);
    return data;
  },

  /** The brief of a ticket's place, asked through the job; a ticket with no
   *  place carries the `no_place` gap. */
  async ticketPlaceBrief(ticketId: number): Promise<PlaceBrief> {
    const { data } = await apiClient.get<PlaceBrief>(`/tickets/${ticketId}/place/brief`);
    return data;
  },

  /** A page of the site's timeline, newest first. */
  async siteTimeline(siteId: number, params: PlaceTimelineParams = {}): Promise<PlaceTimelinePage> {
    const { data } = await apiClient.get<PlaceTimelinePage>(`/places/sites/${siteId}/timeline`, {
      params: timelineQuery(params),
    });
    return data;
  },

  /** A page of a location's timeline: its own and the locations inside it. */
  async locationTimeline(
    locationId: number,
    params: PlaceTimelineParams = {},
  ): Promise<PlaceTimelinePage> {
    const { data } = await apiClient.get<PlaceTimelinePage>(
      `/places/locations/${locationId}/timeline`,
      { params: timelineQuery(params) },
    );
    return data;
  },
};
