import { computed, ref, watch, type Ref } from 'vue'
import { storeToRefs } from 'pinia'
import { useMyWorkspacesStore } from '@/stores/myWorkspaces'
import { caughtUp, subscribe } from '@/sync/lifecycle'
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
 * or a fetch deferred until the runtime is ready). `failed` says the
 * subscribe itself rejected, so a view with no rows can say the load failed
 * rather than that there is nothing; `retry` starts the load over.
 * `alongside` runs per workspace, at the same time as its bootstrap, for
 * workspace-scoped loads the view also needs (its saved views), so they
 * don't wait for every ticket.
 */
export function useWorkspaceGroupSubscription(
  alongside?: (workspaceId: number) => unknown,
): {
  ready: Ref<boolean>
  populated: Readonly<Ref<boolean>>
  failed: Readonly<Ref<boolean>>
  retry: () => void
} {
  const { activeWorkspaceId } = storeToRefs(useMyWorkspacesStore())
  const ready = ref(false)
  // True only while the pool reflects the server: `ready` clears loading
  // states even on a failed bootstrap, but a first-run decision ("this
  // workspace has no tickets") must not be made on an empty pool that
  // simply never loaded. Reactive to the runtime, since a subscribe made
  // before hydration finishes bootstraps later.
  const populated = computed(() => ready.value && caughtUp.value)
  // Only a rejection is a failure: a bootstrap still streaming elsewhere
  // (another view's, or one deferred until hydration) is a load in progress.
  // INTERIM(the sync layer's exported load state, from the sync stream)
  const rejected = ref(false)
  const failed = computed(() => rejected.value && !caughtUp.value)

  watch(
    activeWorkspaceId,
    async (id) => {
      if (id == null) return
      ready.value = false
      rejected.value = false
      const subscribed = subscribeShared(`workspace:${id}`).catch((error) => {
        rejected.value = true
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

  // A failed bootstrap leaves its group subscribed, so subscribing again
  // would not fetch it; a reload hydrates and bootstraps from the start.
  // INTERIM(the sync layer's retry, from the sync stream)
  const retry = () => window.location.reload()

  return { ready, populated, failed, retry }
}
