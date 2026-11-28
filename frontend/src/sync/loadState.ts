/**
 * The load state of one sync group, the single answer to "can this view
 * trust what the pool shows for the group":
 *
 * - `idle`: not subscribed (or the runtime isn't open).
 * - `loading`: subscribed, not brought current yet this session. A snapshot
 *   or a delta catch-up is pending or under way; a warm launch paints cached
 *   rows meanwhile.
 * - `ready`: brought current, and the pool reflects the server.
 * - `reconnecting`: was brought current, but the live stream came back after
 *   a gap and the delta that covers it hasn't landed yet. The rows shown are
 *   the last known ones.
 * - `failed`: the group's snapshot didn't complete (a request error, a cut
 *   stream) and nothing has loaded it this session. A real error, not "not
 *   caught up": the poll retries it every 30 seconds (see
 *   LifecycleState.snapshotsOwed), and `retrySyncLoad` retries it now. A group
 *   that did load once is never `failed` again in the session: a failed
 *   refresh leaves what it showed.
 */
import { computed, toValue, type MaybeRefOrGetter, type Ref } from 'vue'
import * as pool from '@nosdesk/core/sync/pool'
import { caughtUp, loadTick, state } from './runtimeState'

export type SyncLoadState = 'idle' | 'loading' | 'ready' | 'reconnecting' | 'failed'

/** The load state of `group` now (not reactive; see useSyncLoadState). */
export function syncLoadState(group: string): SyncLoadState {
  if (!pool.getSubscribedGroups().has(group)) return 'idle'
  if (state.loadedGroups.has(group)) return state.caughtUp ? 'ready' : 'reconnecting'
  if (state.snapshotsOwed.has(group) && !state.bootstrapping.has(group)) return 'failed'
  return 'loading'
}

/** The load state of `group`, reactive: it follows subscribes, snapshots,
 * deltas, reconnects and retries. `null` reads as `idle`. */
export function useSyncLoadState(
  group: MaybeRefOrGetter<string | null | undefined>,
): Readonly<Ref<SyncLoadState>> {
  return computed(() => {
    void loadTick.value
    void caughtUp.value
    const g = toValue(group)
    return g ? syncLoadState(g) : 'idle'
  })
}
