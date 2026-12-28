// Clients (location 1.2, P14): the organisations a workspace serves, a label
// on sites, people, assets and tickets. The pool row mirrors
// `backend/sync-models/client.json`; the REST shapes mirror
// `handlers::clients`.

/** A client in the sync pool: staff hold every client, a requester their
 *  own. No notes. */
export interface ClientRow {
  id: number;
  name: string;
  /** A short code ("ACME"). */
  code: string | null;
  archived_at: string | null;
  updated_at: string;
}

/** A client as the REST routes give it to staff. */
export interface Client {
  id: number;
  name: string;
  code: string | null;
  /** Staff only. */
  notes: string | null;
  /** The id it has in the system it came from (an import's organization). */
  external_ref: string | null;
  source: 'manual' | 'api' | 'import';
  import_job_id: string | null;
  archived_at: string | null;
  created_at: string;
  created_by: string | null;
  updated_at: string;
}

/** A client as a requester is given their own: name and code. */
export interface ClientName {
  id: number;
  name: string;
  code: string | null;
}

/** How a person came to belong to a client: set by staff, joined by a
 *  trusted address's domain, imported, or from the directory. */
export type ClientSource = 'manual' | 'domain' | 'import' | 'directory';

/** A mail domain that names a client. */
export interface ClientDomain {
  id: number;
  client_id: number;
  domain: string;
  created_at: string;
  created_by: string | null;
}

/** What one domain of a client means for the people at it. */
export interface DomainPeople {
  domain: string;
  /** Added by the change (false: the client had it already). */
  added: boolean;
  /** Join now: their address is trusted here and they have no client. */
  joining: number;
  /** At the domain with no client, their address not trusted yet: they
   *  join once it is. */
  waiting: number;
  /** At the domain in another client already, which a domain never
   *  replaces. */
  elsewhere: number;
}

/** What replacing a client's domains does, or did. */
export interface DomainChange {
  domains: DomainPeople[];
  removed: string[];
  /** People a removed domain had brought in, who leave the client. */
  leaving: number;
  /** Nothing was written. */
  preview: boolean;
}

/** A client at a glance, for staff. */
export interface ClientBrief {
  client: Client;
  domains: string[];
  counts: {
    sites: number;
    people: number;
    people_by_source: Partial<Record<ClientSource, number>>;
    assets: number;
    open_tickets: number;
  };
}

/** A person's client after `PUT /api/users/{uuid}/client`. */
export interface PersonClient {
  user_uuid: string;
  client_id: number | null;
  client_source: ClientSource | null;
}

/** Where a person works after `PUT /api/users/{uuid}/work-site`: a site,
 *  and a location inside it, or neither. */
export interface PersonWorkSite {
  user_uuid: string;
  site_id: number | null;
  location_id: number | null;
}
