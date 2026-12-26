import { computed, ref, watch, type Ref } from 'vue'
import { storeToRefs } from 'pinia'
import { useMyWorkspacesStore } from '@/stores/myWorkspaces'
import { retrySyncLoad, subscribe, useSyncLoadState } from '@/sync/lifecycle'
import { logger } from '@nosdesk/core/utils/logger'

/** The subscribe in flight per group. `subscribe` returns at once for a
 *  group already subscribed, so a second view (the list opened while the
 *  dashboard's bootstrap still streams) waits on the first view's call
 *  instead of reading a load still running as one that failed. */
const inflight = new Map<string, Promise<void>>()

function subscribeShared(group: string): Promise<void> {
  let pending = inflight.get(group)
  if (!pending) {
    pending = subscribe(group).finally(() => inflight.delete(group))
    inflight.set(group, pending)
  }
  return pending
}

/**
 * Subscribe the sync pool to the ACTIVE workspace's group, re-subscribing when
 * the active workspace changes. A workspace switch may reuse the same component
 * instance (the route slug changes but the view stays mounted), so this watches
 * the id rather than firing once in `onMounted`. Replaces the hardcoded
 * `subscribe('workspace:1')` the list views used to call.
 *
 * Returns a `ready` ref that releases once the subscribe for the current
 * workspace settles, resolved OR errored (via `finally`), so a loading gate
 * never sticks on a bootstrap failure. `populated` says the pool reflects
 * the server; until it does, a view with no rows is still loading, whatever
 * `ready` says (`subscribe` returns at once for a group already subscribed
 * or a fetch deferred until the runtime is ready). Both `populated` and
 * `failed` read the group's sync load state (`useSyncLoadState`): `failed`
 * says its snapshot didn't complete, so a view with no rows can say the load
 * failed rather than that there is nothing; `retry` is `retrySyncLoad`.
 * `alongside` runs per workspace, at the same time as its bootstrap, for
 * workspace-scoped loads the view also needs (its saved views), so they
 * don't wait for every ticket.
 */
export function useWorkspaceGroupSubscription(
  alongside?: (workspaceId: number) => unknown,
  /** Subscribe only while this holds (the app frame: staff only). */
  enabled: () => boolean = () => true,
): {
  ready: Ref<boolean>
  populated: Readonly<Ref<boolean>>
  failed: Readonly<Ref<boolean>>
  retry: () => void
} {
  const { activeWorkspaceId } = storeToRefs(useMyWorkspacesStore())
  const ready = ref(false)
  const workspaceId = computed(() => (enabled() ? activeWorkspaceId.value : null))
  const group = computed(() =>
    workspaceId.value == null ? null : `workspace:${workspaceId.value}`,
  )
  const load = useSyncLoadState(group)
  // True only while the pool reflects the server: `ready` clears loading
  // states even on a failed bootstrap, but a first-run decision ("this
  // workspace has no tickets") must not be made on an empty pool that
  // simply never loaded. A group brought current once stays populated while
  // a reconnect catches it up, so the decision doesn't flap with the stream.
  const populated = computed(
    () => ready.value && (load.value === 'ready' || load.value === 'reconnecting'),
  )
  // A bootstrap still streaming elsewhere (another view's, or one deferred
  // until hydration) is `loading`, not a failure.
  const failed = computed(() => load.value === 'failed')

  watch(
    workspaceId,
    async (id) => {
      if (id == null) return
      ready.value = false
      const subscribed = subscribeShared(`workspace:${id}`).catch((error) => {
        logger.warn('Subscribing to the workspace failed', { workspaceId: id, error })
      })
      // Runs whether or not the bootstrap gets through: a warm pool still
      // shows its rows, and its saved views must load for them.
      try {
        await Promise.all([subscribed, alongside?.(id)])
      } finally {
        ready.value = true
      }
    },
    { immediate: true },
  )

  // A failed snapshot is owed and retried by the sync layer on its own;
  // "try again" retries it now.
  const retry = () => {
    void retrySyncLoad()
  }

  return { ready, populated, failed, retry }
}
