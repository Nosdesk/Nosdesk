import apiClient from '../apiClient';
import type { AssetMove, AssetStandin, AssetStandinEndReason } from '../types/asset';
import type { StandinBody } from './assetLifecycleService';

/** Pinia Colada cache keys for stand-ins. Invalidate on an `asset_standin`
 *  sync action. */
export const assetStandinKeys = {
  root: ['asset-standins'] as const,
  list: (params: StandinListParams) => ['asset-standins', params] as const,
};

export interface StandinListParams {
  /** Live (true) or ended (false) only. */
  active?: boolean;
  site_id?: number;
  /** With this asset on either side. */
  asset_id?: number;
  limit?: number;
}

/** Starting a stand-in for an asset on its own, away from a status change. */
export interface StartStandinBody extends StandinBody {
  /** ISO timestamp; now when left out. */
  started_at?: string | null;
  ticket_id?: number | null;
  /** A record of the original's that sent it away. */
  record_id?: number | null;
}

/** Ending a stand-in. Every part is ticked when left out. */
export interface EndStandinBody {
  reason?: Exclude<AssetStandinEndReason, 'became_replacement'>;
  ended_at?: string | null;
  /** The original back to its usual place. */
  return_original?: boolean;
  /** The stand-in back to its usual place, else where it came from. */
  return_standin?: boolean;
  /** The stand-in's status back to what it was. */
  restore_status?: boolean;
}

export interface StandinStarted {
  standin: AssetStandin;
  /** The stand-in's move to the original's place; null when it didn't
   *  move. */
  move: AssetMove | null;
  status_changed: boolean;
  assignment: { copied: string[]; skipped: string[]; groups_added: number[] } | null;
}

export interface StandinEnded {
  standin: AssetStandin;
  original_returned: AssetMove | null;
  standin_returned: AssetMove | null;
  status_restored: boolean;
  loan_returned: number | null;
}

export const assetStandinService = {
  /** The swap history, newest first. Staff only. */
  async list(params: StandinListParams = {}): Promise<AssetStandin[]> {
    const { data } = await apiClient.get<{ standins: AssetStandin[] }>('/assets/standins', {
      params,
    });
    return data.standins;
  },

  async start(assetId: number, body: StartStandinBody): Promise<StandinStarted> {
    const { data } = await apiClient.post<StandinStarted>(`/assets/${assetId}/standins`, body);
    return data;
  },

  async end(standinId: number, body: EndStandinBody = {}): Promise<StandinEnded> {
    const { data } = await apiClient.post<StandinEnded>(
      `/assets/standins/${standinId}/end`,
      body,
    );
    return data;
  },
};
