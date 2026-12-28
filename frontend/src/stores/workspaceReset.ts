/**
 * Tear down all *workspace-scoped* client state.
 *
 * One routine shared by two callers:
 *   - `logout()` (account/session teardown layers this on top), and
 *   - the in-app workspace switch (Model C), which resets + re-hydrates
 *     instead of reloading to another subdomain.
 *
 * Scope boundary: this resets state that belongs to the *current workspace*
 * (config stores, the sync pool, SSE, collab, cached queries). It deliberately
 * does NOT touch account/session state (the signed-in user, cookies, the
 * device-level theme, the account's cached queries listed in
 * `accountQueryKeys`), which survives a workspace switch; `logout()` owns
 * clearing those, and a sign-out reset drops the account queries too.
 * Branding is also out of scope on purpose: logout keeps the current
 * workspace's brand so the login page stays branded, and the switch re-fetches
 * the new workspace's brand directly (no flash to default), so it is
 * re-applied at each hydration boundary rather than reset here.
 *
 * Stores are imported dynamically (like `logout()`), keeping load order loose
 * and avoiding static import cycles with the stores this touches.
 */
import { logger } from '@nosdesk/core/utils/logger';
import { ACCOUNT_SCOPED_QUERY_KEYS } from '@/stores/accountQueryKeys';

/**
 * Why the workspace's state is going. On sign-out every local copy of a
 * collaborative doc is deleted, including ones other tabs have open: those
 * tabs are signed out too, so their copies are the signed-out person's data.
 * On a switch, docs another tab has open are kept, since that tab may still
 * be working in either workspace. A lost session (it expired, or the server
 * ended it) is a sign-out, except that the person's stored reply drafts are
 * kept for when they sign back in.
 */
export type WorkspaceResetReason = 'sign-out' | 'session-lost' | 'switch';

export async function resetWorkspaceScopedState(reason: WorkspaceResetReason): Promise<void> {
  enteredSlug = null;
  // Sync runtime, SSE bridge, and collab IndexedDB, first: stopping the poll
  // and the stream before the workspace is cleared below means neither fires
  // with no workspace set. The sync pool's IDB is keyed
  // by (user, schema) with no workspace today, so a full teardown is the only
  // way to keep one workspace's rows from bleeding into the next; re-hydration
  // is the caller's job.
  try {
    const [{ tearDown }, { detachSseBridge }, { purgeAllCollabDocs }, { useCollabSessionStore }] =
      await Promise.all([
        import('@/sync/lifecycle'),
        import('@/sync/sseBridge'),
        import('@/utils/collabLocalCache'),
        import('@/stores/collabSession'),
      ]);
    detachSseBridge();
    await tearDown();
    // Open notes' connections belong to the workspace being left; closed
    // before their local copies go.
    await useCollabSessionStore().closeAll();
    await purgeAllCollabDocs({ includeOpen: reason !== 'switch' });
  } catch (e) {
    logger.error('Failed to tear down the sync runtime', e);
  }

  // Config stores that cache a slow-moving, workspace-scoped set. Reset
  // independently so one failure doesn't skip the rest.
  const storeResets = await Promise.allSettled([
    import('@nosdesk/core/stores/featureFlags').then((m) => m.useFeatureFlagsStore().reset()),
    import('@nosdesk/core/stores/workflowStates').then((m) => m.useWorkflowStatesStore().reset()),
    import('@/composables/useWorkspaceCapabilities').then((m) =>
      m.resetWorkspaceCapabilities(),
    ),
    import('@/composables/useWorkspaceFeatures').then((m) => m.resetWorkspaceFeatures()),
    import('@/composables/exchangeRatesMeta').then((m) => m.resetMetaExchangeRates()),
    import('@/stores/savedViews').then((m) => m.useSavedViewsStore().reset()),
    import('@/stores/assetGroups').then((m) => m.useAssetGroupsStore().reset()),
    // Recent-users picker: workspace-scoped (its members), but persisted to
    // localStorage keyed by account, so it is NOT covered by the query-cache
    // clear below. Without this, switching workspace leaves the previous
    // workspace's users in the "Recent" picker. (recentTickets is a Pinia
    // Colada query, so the cache clear below already resets it.)
    import('@/stores/recentUsers').then((m) => m.useRecentUsersStore().clear()),
    // Recently picked places: site and location ids in localStorage.
    import('@/components/places/picker/recentPlaces').then((m) => m.clearRecentPlaces()),
    // Ticket drafts persist by ticket id, which repeats across workspaces on
    // one origin; on a switch this workspace's stay under its own key and
    // the new workspace's are loaded when its slug is published
    // (enterWorkspace). At sign-out they are removed: they are the
    // signed-out person's. A lost session only unloads them; stored under
    // the account, they show to no one else and load again when it signs
    // back in.
    import('@nosdesk/core/stores/ticketDrafts').then((m) => {
      const drafts = m.useTicketDraftsStore();
      if (reason === 'sign-out') drafts.signOut();
      else if (reason === 'session-lost') drafts.setAccount(null);
      else drafts.setScope(null);
    }),
    // Staged reply files, by ticket id too, and uploading as the person who
    // staged them.
    import('@nosdesk/core/stores/ticketUi').then((m) => m.useTicketUiStore().clearAll()),
    // Plugins are the workspace's enabled set; their slot and action
    // registrations must not follow the user to the next workspace.
    import('@/plugins').then((m) => m.unloadAllPlugins()),
  ]);
  for (const r of storeResets) {
    if (r.status === 'rejected') {
      logger.error('Failed to reset a workspace-scoped store', r.reason);
    }
  }

  // Pinia Colada query cache. Drop every workspace-scoped entry rather than
  // invalidate: an invalidated-but-not-removed entry keeps the previous
  // workspace's data, which a cache-first read on the next workspace would
  // serve before refetching. Colada has no clear(), so remove entries
  // explicitly.
  //
  // A switch keeps the account's queries: they hold the same data in either
  // workspace, and the workspace list is what the active workspace (and so
  // every collab doc id) resolves from, so dropping it left an open note with
  // no editor until it refetched. They are invalidated instead, so a
  // membership change (joined, removed) still lands on the next round trip.
  try {
    const { useQueryCache } = await import('@pinia/colada');
    const cache = useQueryCache();
    const keep = reason === 'switch' ? ACCOUNT_SCOPED_QUERY_KEYS : [];
    const kept = new Set(keep.flatMap((key) => cache.getEntries({ key: [...key] })));
    for (const entry of cache.getEntries()) {
      if (!kept.has(entry)) cache.remove(entry);
    }
    for (const key of keep) {
      cache.invalidateQueries({ key: [...key] }).catch((e: unknown) => {
        logger.error('Failed to refresh an account query', e);
      });
    }
  } catch (e) {
    logger.error('Failed to clear the query cache', e);
  }

  // Drop the selected-workspace slug so the axios interceptor stops sending a
  // stale `X-Nosdesk-Workspace` header; the next workspace navigation re-sets it.
  try {
    const { setActiveWorkspaceSlug } = await import('@/services/activeWorkspace');
    setActiveWorkspaceSlug(null);
  } catch (e) {
    logger.error('Failed to clear the active workspace slug', e);
  }

  // Drop the cached collab WS token: it's workspace-bound, so a token minted for
  // the old workspace would be refused when opening a doc in the new one.
  try {
    const { resetCollabToken } = await import('@/services/collabToken');
    resetCollabToken();
  } catch (e) {
    logger.error('Failed to clear the collab token', e);
  }

  // The same for the file tokens videos stream with.
  try {
    const { resetFileToken } = await import('@/services/fileToken');
    resetFileToken();
  } catch (e) {
    logger.error('Failed to clear the file tokens', e);
  }
}

// The workspace whose state is loaded, so it loads once per session and
// workspace. A signed-out visit publishes the slug from the URL but enters
// nothing; the first navigation once signed in enters. The reset clears it.
let enteredSlug: string | null = null;

/**
 * The other half of a switch: what a workspace needs loaded once its slug is
 * published (so the selection header is set). The workspace guard calls it on
 * every navigation into a workspace while a session is held; it loads only
 * when this session hasn't entered that workspace yet.
 */
export async function enterWorkspace(slug: string): Promise<void> {
  if (enteredSlug === slug) return;
  enteredSlug = slug;
  const loads = await Promise.allSettled([
    import('@nosdesk/core/stores/ticketDrafts').then((m) =>
      m.useTicketDraftsStore().setScope(slug),
    ),
    import('@/stores/branding').then((m) => m.useBrandingStore().loadWorkspaceBranding()),
    import('@/plugins').then((m) => m.loadPlugins()),
  ]);
  for (const r of loads) {
    if (r.status === 'rejected') {
      logger.error('Failed to load workspace-scoped state', r.reason);
    }
  }
}
