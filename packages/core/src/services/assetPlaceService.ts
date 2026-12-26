import apiClient from '../apiClient';
import type { Asset, AssetMove, AssetWhereabouts } from '../types/asset';

/** Pinia Colada cache keys for an asset's place and moves. Invalidate on an
 *  `asset_move` sync action for the asset. */
export const assetPlaceKeys = {
  root: ['asset-place'] as const,
  forAsset: (assetId: number) => ['asset-place', assetId] as const,
  moves: (assetId: number) => ['asset-moves', assetId] as const,
};

/** Where to move an asset: both null for no recorded place. */
export interface MoveAssetBody {
  site_id: number | null;
  location_id?: number | null;
  /** ISO timestamp; now when left out. A past moment backdates the move,
   *  which fills history without moving the asset today when a later move
   *  exists. */
  occurred_at?: string | null;
  /** The place becomes the asset's usual one. */
  sets_home?: boolean;
  note?: string | null;
  ticket_id?: number | null;
}

/** A move's answer: `move` is null when the asset was already there. */
export interface MoveAssetResult {
  move: AssetMove | null;
  asset: Asset;
}

export interface BulkMoveResult {
  moved: number[];
  already_there: number[];
}

export const assetPlaceService = {
  async whereabouts(assetId: number): Promise<AssetWhereabouts> {
    const { data } = await apiClient.get<AssetWhereabouts>(`/assets/${assetId}/place`);
    return data;
  },

  /** Newest first; `before` (a move id) pages back. */
  async moves(assetId: number, before?: number, limit?: number): Promise<AssetMove[]> {
    const { data } = await apiClient.get<{ moves: AssetMove[] }>(`/assets/${assetId}/moves`, {
      params: { before, limit },
    });
    return data.moves;
  },

  async move(assetId: number, body: MoveAssetBody): Promise<MoveAssetResult> {
    const { data } = await apiClient.post<MoveAssetResult>(`/assets/${assetId}/moves`, body);
    return data;
  },

  /** Every asset moves, or none does. */
  async moveMany(assetIds: number[], body: MoveAssetBody): Promise<BulkMoveResult> {
    const { data } = await apiClient.post<BulkMoveResult>('/assets/moves', {
      asset_ids: assetIds,
      ...body,
    });
    return data;
  },
};
