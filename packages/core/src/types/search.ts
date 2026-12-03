import { translate } from '../i18n';

/**
 * Entity types that can be searched
 */
export type SearchEntityType =
  | 'ticket'
  | 'comment'
  | 'documentation'
  | 'attachment'
  | 'device'
  | 'user'
  | 'project'
  | 'site'
  | 'site_location'
  | 'client';

/**
 * A single search result
 */
export interface SearchResult {
  id: string;
  entity_type: SearchEntityType;
  entity_id: number;
  title: string;
  preview: string;
  url: string;
  score: number;
  updated_at?: string;
  /** Only set for `entity_type === "comment"`; true means the hit
   *  is an internal note. Drives the per-row "Internal" badge so
   *  staff can tell at a glance that a search hit came from a
   *  working note rather than the public conversation. Non-staff
   *  callers never see these results (the backend filters them
   *  out before they reach the wire). */
  is_internal?: boolean;
}

/**
 * Search API response
 */
export interface SearchResponse {
  results: SearchResult[];
  total: number;
  query: string;
  took_ms: number;
}

/**
 * Result ordering. `relevance` is BM25 score (the default); `updated`
 * orders newest-first by the `updated_at` field. Mirrors the backend
 * `SortOrder`; the backend tolerates an unknown value by falling back to
 * relevance, so an older client omitting this stays correct.
 */
export type SearchSortOrder = 'relevance' | 'updated';

/**
 * Search query parameters
 */
export interface SearchParams {
  q: string;
  limit?: number;
  types?: string;
  sort?: SearchSortOrder;
  /** `from:` person filter — the author's UUID. Restricts results to
   *  documents attributed to that person (ticket requester, comment
   *  author, doc last-editor). */
  author?: string;
}

/**
 * Index statistics (admin only)
 */
export interface IndexStats {
  total_documents: number;
  by_type: Record<string, number>;
  index_size_bytes: number;
  is_rebuilding: boolean;
}

/**
 * Rebuild response
 */
export interface RebuildResponse {
  success: boolean;
  message: string;
  stats: {
    tickets: number;
    comments: number;
    documentation: number;
    attachments: number;
    devices: number;
    users: number;
    projects: number;
    total: number;
  };
}

/**
 * Results grouped by entity type for display
 */
export interface GroupedSearchResults {
  tickets: SearchResult[];
  comments: SearchResult[];
  documentation: SearchResult[];
  attachments: SearchResult[];
  devices: SearchResult[];
  users: SearchResult[];
  projects: SearchResult[];
  /** Sites, and the locations inside them: returned only to a search that
   *  asks for them by kind (`PLACE_SEARCH_TYPES`). */
  sites: SearchResult[];
  siteLocations: SearchResult[];
  /** Clients, opted into with the places (`PLACE_SEARCH_TYPES`): staff
   *  find every client, a requester only their own. */
  clients: SearchResult[];
}

// A frontend icon-registry key (@/components/common/icons in the web app).
// Loosened to `string` here so @nosdesk/core stays headless; the host's
// `<Icon>` component resolves and validates the name at render.
type IconName = string;

/**
 * Entity type metadata, single source of truth for display
 * properties. The `key` maps to the GroupedSearchResults property
 * name. The `icon` is a registry name resolved via the shared
 * `<Icon>` component, never a raw path. `labelKey` is a Fluent
 * key, resolved at render time via `translate()` (see
 * `getEntityTypeLabel`).
 */
export const ENTITY_TYPE_CONFIG: Record<SearchEntityType, {
  key: keyof GroupedSearchResults;
  labelKey: string;
  labelFallback: string;
  icon: IconName;
}> = {
  ticket:        { key: 'tickets',       labelKey: 'search-entity-type-tickets',       labelFallback: 'Tickets',       icon: 'ticket' },
  comment:       { key: 'comments',      labelKey: 'search-entity-type-comments',      labelFallback: 'Comments',      icon: 'comment' },
  documentation: { key: 'documentation', labelKey: 'search-entity-type-documentation', labelFallback: 'Documentation', icon: 'document' },
  attachment:    { key: 'attachments',   labelKey: 'search-entity-type-attachments',   labelFallback: 'Attachments',   icon: 'paperclip' },
  device:        { key: 'devices',       labelKey: 'search-entity-type-devices',       labelFallback: 'Devices',       icon: 'device' },
  user:          { key: 'users',         labelKey: 'search-entity-type-users',         labelFallback: 'Users',         icon: 'user' },
  project:       { key: 'projects',      labelKey: 'search-entity-type-projects',      labelFallback: 'Projects',      icon: 'folder' },
  site:          { key: 'sites',         labelKey: 'search-entity-type-sites',         labelFallback: 'Sites',         icon: 'mapPin' },
  site_location: { key: 'siteLocations', labelKey: 'search-entity-type-site-locations', labelFallback: 'Locations',    icon: 'mapPin' },
  client:        { key: 'clients',       labelKey: 'search-entity-type-clients',       labelFallback: 'Clients',       icon: 'building' },
};

/** The place kinds, and clients with them. The server returns a site, a
 *  location or a client only to a search whose `types` names one, so an
 *  app with no row for them never loses a result slot to one. */
export const PLACE_SEARCH_TYPES: readonly SearchEntityType[] = ['site', 'site_location', 'client'];

/** Every kind the palette has a row for, as a `types` value: what a search
 *  across everything sends once it wants places too. */
export function allSearchTypes(): string {
  return (Object.keys(ENTITY_TYPE_CONFIG) as SearchEntityType[]).join(',');
}

/** Display order for search result groups */
export const ENTITY_DISPLAY_ORDER: SearchEntityType[] = [
  'ticket', 'project', 'documentation', 'device', 'client', 'site', 'site_location', 'user', 'comment', 'attachment',
];

/** Create an empty GroupedSearchResults object */
export function emptyGroupedResults(): GroupedSearchResults {
  return {
    tickets: [],
    comments: [],
    documentation: [],
    attachments: [],
    devices: [],
    users: [],
    projects: [],
    sites: [],
    siteLocations: [],
    clients: [],
  };
}

/**
 * The results of a kind the palette has a row for (one in
 * `ENTITY_TYPE_CONFIG`). Any other kind is left out, which keeps a kind
 * the palette can't show or open out of its list and count if a newer
 * server ever sends one.
 */
export function knownResults(results: SearchResult[]): SearchResult[] {
  return results.filter((r) => Object.prototype.hasOwnProperty.call(ENTITY_TYPE_CONFIG, r.entity_type));
}

/** Group a flat list of results by entity type */
export function groupResultsByType(results: SearchResult[]): GroupedSearchResults {
  const grouped = emptyGroupedResults();
  for (const result of results) {
    const key = ENTITY_TYPE_CONFIG[result.entity_type]?.key;
    if (key) grouped[key].push(result);
  }
  return grouped;
}

/** Get display label for an entity type */
export function getEntityTypeLabel(type: SearchEntityType): string {
  const cfg = ENTITY_TYPE_CONFIG[type];
  if (!cfg) return type;
  return translate(cfg.labelKey, undefined, cfg.labelFallback);
}
