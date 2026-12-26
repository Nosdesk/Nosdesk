/**
 * "Use where I am" (E18): centre a map on the device, once, when someone
 * drops or moves a pin on a phone. Jobber's fix for a wrong pin at the door.
 *
 * The position goes to the caller's `found` and nowhere else: it isn't
 * kept here or anywhere on the device, and it reaches the server only as
 * the pin the person then confirms.
 *
 * Offered only where it can work:
 * - on a phone (the caller says so);
 * - in a browser that can say where it is, on a page the server lets ask
 *   (`Permissions-Policy: geolocation=(self)`, sent only while the server
 *   draws maps);
 * - not inside the native app, whose shell doesn't declare the location
 *   permission yet, so the request would only ever fail there.
 */
import { computed, ref, toValue, type ComputedRef, type MaybeRefOrGetter, type Ref } from 'vue'
import type { LatLon } from '@nosdesk/core/utils/mapTiles'
import { isTauriRuntime } from '@/platform'

/** Whether this page may ask the device where it is. */
export function canAskPosition(): boolean {
  if (typeof navigator === 'undefined' || !('geolocation' in navigator) || isTauriRuntime()) return false
  // Chromium says whether the page's policy lets it ask; elsewhere the
  // request itself answers.
  const policy = (document as Document & { featurePolicy?: { allowsFeature?: (name: string) => boolean } }).featurePolicy
  return policy?.allowsFeature ? policy.allowsFeature('geolocation') : true
}

export interface UseWhereIAm {
  /** Draw the action at all. */
  available: ComputedRef<boolean>
  /** A request is out. */
  locating: Ref<boolean>
  /** The last request failed: say so, and that the map still moves by hand. */
  failed: Ref<boolean>
  /** Ask once; `found` gets the position. */
  locate: () => void
  /** Forget a failure, when the step is left. */
  reset: () => void
}

export function useWhereIAm(phone: MaybeRefOrGetter<boolean | undefined>, found: (point: LatLon) => void): UseWhereIAm {
  const locating = ref(false)
  const failed = ref(false)
  const available = computed(() => !!toValue(phone) && canAskPosition())

  function locate(): void {
    if (!available.value || locating.value) return
    locating.value = true
    failed.value = false
    navigator.geolocation.getCurrentPosition(
      (position) => {
        locating.value = false
        found({ lat: position.coords.latitude, lon: position.coords.longitude })
      },
      () => {
        locating.value = false
        failed.value = true
      },
      { enableHighAccuracy: true, timeout: 10000, maximumAge: 0 },
    )
  }

  return {
    available,
    locating,
    failed,
    locate,
    reset: () => {
      failed.value = false
    },
  }
}
