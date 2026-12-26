// Clients over REST (`/api/clients`), a person's client and an asset's, and
// where a person works.
// Clients also reach the sync pool by name; these routes carry what the pool
// leaves out (notes, domains, counts) and the writes, which are staff's.
import apiClient from '../apiClient';
import type {
  Client,
  ClientBrief,
  ClientDomain,
  ClientName,
  DomainChange,
  PersonClient,
  PersonWorkSite,
} from '../types/clients';

/** Pinia Colada cache keys. Invalidate on any `client` action. */
export const clientsKeys = {
  all: ['clients'] as const,
  list: (includeArchived: boolean) => ['clients', 'list', includeArchived] as const,
  client: (id: number) => ['clients', id] as const,
  domains: (id: number) => ['clients', id, 'domains'] as const,
  brief: (id: number) => ['clients', id, 'brief'] as const,
};

export interface ClientBody {
  name: string;
  code?: string | null;
  notes?: string | null;
  external_ref?: string | null;
}

/** A field left out keeps its value; `null` clears one that may be empty. */
export type ClientEdit = Partial<ClientBody>;

export const clientsService = {
  /** Staff get every client; a requester their own, name and code only. */
  async listClients(includeArchived = false): Promise<Array<Client | ClientName>> {
    const { data } = await apiClient.get<{ clients: Array<Client | ClientName> }>('/clients', {
      params: { include_archived: includeArchived },
    });
    return data.clients;
  },

  async getClient(id: number): Promise<Client | ClientName> {
    const { data } = await apiClient.get<Client | ClientName>(`/clients/${id}`);
    return data;
  },

  async createClient(body: ClientBody): Promise<Client> {
    const { data } = await apiClient.post<Client>('/clients', body);
    return data;
  },

  async updateClient(id: number, edit: ClientEdit): Promise<Client> {
    const { data } = await apiClient.patch<Client>(`/clients/${id}`, edit);
    return data;
  },

  /** Out of pickers; every label stays, and its domains bring no one in. */
  async archiveClient(id: number): Promise<Client> {
    const { data } = await apiClient.post<Client>(`/clients/${id}/archive`);
    return data;
  },

  async restoreClient(id: number): Promise<Client> {
    const { data } = await apiClient.post<Client>(`/clients/${id}/restore`);
    return data;
  },

  async listDomains(id: number): Promise<ClientDomain[]> {
    const { data } = await apiClient.get<{ domains: ClientDomain[] }>(`/clients/${id}/domains`);
    return data.domains;
  },

  /** The client's domains become `domains`. With `preview`, says who would
   *  join or leave ("12 people at acme.com will join Acme") and writes
   *  nothing. Only people whose address the workspace trusts join. */
  async replaceDomains(id: number, domains: string[], preview = false): Promise<DomainChange> {
    const { data } = await apiClient.put<DomainChange>(`/clients/${id}/domains`, {
      domains,
      preview,
    });
    return data;
  },

  async getBrief(id: number): Promise<ClientBrief> {
    const { data } = await apiClient.get<ClientBrief>(`/clients/${id}/brief`);
    return data;
  },

  /** A person's client, set by hand; `null` takes them out of theirs. */
  async setPersonClient(userUuid: string, clientId: number | null): Promise<PersonClient> {
    const { data } = await apiClient.put<PersonClient>(`/users/${userUuid}/client`, {
      client_id: clientId,
    });
    return data;
  },

  /** Where a person works: a site of their client or one with no client,
   *  never a home, and optionally a location inside it. `null` clears it.
   *  Staff set it, for someone whose contact details they may edit. */
  async setPersonWorkSite(
    userUuid: string,
    siteId: number | null,
    locationId: number | null,
  ): Promise<PersonWorkSite> {
    const { data } = await apiClient.put<PersonWorkSite>(`/users/${userUuid}/work-site`, {
      site_id: siteId,
      location_id: siteId == null ? null : locationId,
    });
    return data;
  },

  /** Whose equipment an asset is. Set by hand, never from where it stands;
   *  offer the target site's client on create and on the first move. */
  async setAssetClient(
    assetId: number,
    clientId: number | null,
  ): Promise<{ id: number; client_id: number | null }> {
    const { data } = await apiClient.put<{ id: number; client_id: number | null }>(
      `/assets/${assetId}/client`,
      { client_id: clientId },
    );
    return data;
  },
};
