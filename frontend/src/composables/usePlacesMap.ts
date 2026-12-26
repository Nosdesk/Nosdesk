/**
 * Whether this workspace draws maps, and where their tiles come from.
 *
 * The effective map is on only when the server offers location
 * (`LOCATION_ENABLED`, with a tile source) and the workspace's `maps` engine
 * is on. Every Places screen asks here before it mounts a `<LocationMap>`,
 * so a workspace with the map off makes no tile request at all: the map
 * pane isn't drawn, and the tree, the address and Open in Maps carry on.
 */
import { computed, type ComputedRef } from 'vue'
import {
  getTileArchiveVersion,
  getTileBase,
  instanceConfigResolvedRef,
  isLocationEnabled,
} from '@nosdesk/core/services/instanceConfig'
import { versionedTileSource, type TileSource } from '@nosdesk/core/utils/mapTiles'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'

export interface UsePlacesMap {
  mapOn: ComputedRef<boolean>
  /** Null while the map is off. */
  tileSource: ComputedRef<TileSource | null>
}

export function usePlacesMap(): UsePlacesMap {
  const { isShown } = useWorkspaceFeatures()
  const tileSource = computed<TileSource | null>(() => {
    // The instance settings are plain values; this ref says when they land.
    void instanceConfigResolvedRef.value
    const base = getTileBase()
    if (!isShown('maps') || !isLocationEnabled() || !base) return null
    return versionedTileSource(base, getTileArchiveVersion())
  })
  return { mapOn: computed(() => tileSource.value !== null), tileSource }
}
