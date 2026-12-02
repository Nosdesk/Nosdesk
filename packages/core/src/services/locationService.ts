// Address search (`POST /api/location/search`): free text to up to five
// places on a map, from the address packs on the instance. The text never
// leaves the instance. The route exists only while the operator has turned
// location on; a workspace whose map is off gets `off` and nothing is
// searched.
import apiClient from '../apiClient';
import type { CandidateBody } from './placesService';

/** How close a candidate is to what was typed. */
export type LocationPrecision = 'house' | 'street' | 'locality';

/** Why a search has no candidates. */
export type LocationSearchReason =
  /** A PO box or similar: a delivery point, not a place on a map. */
  | 'postal_address'
  | 'not_found'
  | 'unreadable'
  /** The country has no address pack on this server. */
  | 'country_not_covered'
  /** Nothing said which country to search. */
  | 'country_needed'
  | 'unknown_country'
  /** Search is off for the server or the workspace. */
  | 'off';

/** One place the text may mean. */
export interface LocationCandidate {
  /** The address as matched, on one line. */
  label: string;
  precision: LocationPrecision;
  position: { lat: number; lon: number };
  /** False for a match in a neighbouring place to the one asked for. */
  place_confirmed: boolean;
  /** Coarser than a house, or not in the place asked for. */
  approximate: boolean;
  source: string;
  locality: string;
  postcode: string;
  region: string;
  /** ISO 3166 alpha-2. */
  country: string;
}

export interface LocationSearchResult {
  status: 'found' | 'declined';
  /** Five at most. Empty when declined. */
  candidates: LocationCandidate[];
  reason: LocationSearchReason | null;
  /** The reason in the reader's language, from the server. */
  message: string | null;
  /** The country searched, or asked for when it isn't covered. */
  country: string | null;
  country_from: string | null;
  /** The countries this server can search, as ISO codes. */
  countries: string[];
}

/** Search isn't offered here: an older server, or location turned off. */
const OFF: LocationSearchResult = {
  status: 'declined',
  candidates: [],
  reason: 'off',
  message: null,
  country: null,
  country_from: null,
  countries: [],
};

/** The street line of a candidate: its label up to the town. A town match
 *  has none. A ticket's place takes the street from here, since the
 *  candidate carries the town, postcode, region and country only. */
export function candidateStreet(candidate: LocationCandidate): string | null {
  if (candidate.precision === 'locality') return null;
  // The label is the street, then ", {town} {region} {postcode}". Cut at the
  // town when it is named, so a comma inside the street line survives.
  const label = candidate.label;
  const town = candidate.locality ? label.lastIndexOf(`, ${candidate.locality}`) : -1;
  const cut = town >= 0 ? town : label.lastIndexOf(',');
  const street = (cut >= 0 ? label.slice(0, cut) : '').trim();
  return street || null;
}

/** The candidate as `PUT /api/tickets/{id}/place` takes it. */
export function candidateBody(candidate: LocationCandidate): CandidateBody {
  return {
    position: candidate.position,
    precision: candidate.precision,
    source: candidate.source,
    place_confirmed: candidate.place_confirmed,
    locality: candidate.locality || undefined,
    postcode: candidate.postcode || undefined,
    region: candidate.region || undefined,
    country: candidate.country || undefined,
  };
}

export const locationService = {
  /** Up to five candidates for `text`, or the reason there are none.
   *  `country` is an ISO code; left out, the server picks (the text's own
   *  country, the workspace's, or the only one it has packs for). A server
   *  without the route answers as one with search off. */
  async search(text: string, country?: string | null): Promise<LocationSearchResult> {
    try {
      const { data } = await apiClient.post<LocationSearchResult>('/location/search', {
        text,
        country: country || undefined,
      });
      return {
        ...data,
        candidates: Array.isArray(data.candidates) ? data.candidates : [],
        countries: Array.isArray(data.countries) ? data.countries : [],
      };
    } catch (e) {
      if ((e as { response?: { status?: number } }).response?.status === 404) return OFF;
      throw e;
    }
  },
};
