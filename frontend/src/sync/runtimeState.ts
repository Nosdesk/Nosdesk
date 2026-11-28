/**
 * Runtime state the sync engine modules share: the open IndexedDB handle,
 * the identity the cache was opened under, and the readiness gates every
 * workspace-scoped fetch checks.
 */
import { readonly, ref } from 'vue'
import type * as idb from './idb'
import { sessionGone } from '@nosdesk/core/services/session'
import { workspaceReady } from '@/services/activeWorkspace'

export interface LifecycleState {
  handle: idb.IdbHandle | null
  schemaHash: string
  /** Periodic delta-poll timer, only running when SSE is wedged or
   * unavailable. Cleared on tearDown(). */
  pollTimer: ReturnType<typeof setInterval> | null
  /** True when the user's IndexedDB couldn't be opened (private
   * browsing, quota, blocked). The runtime degrades to memory-only
   * — no persistence, no warm-start, but reads/writes still work. */
  memoryOnly: boolean
  /** Set while a retention resync is wiping and re-bootstrapping. Both the
   * 10s poll and the workspace-ready watch call pullDelta(), and a resync
   * re-bootstraps (which can itself trigger a poll), so without this a single
   * aged-out cursor could start several overlapping wipes. */
  resyncing: boolean
  /** The arguments hydrate() opened the database with. A retention resync
   * wipes and reopens, and `IdbHandle` carries only the derived name, so the
   * inputs have to be kept rather than reverse-engineered from it. */
  openArgs: { userUuid: string; workspaceSlug: string | null } | null
  /** Whether the pool is known to reflect the server: true once a delta or
   * a bootstrap end has brought it current, false again when the live stream
   * reconnects after a gap until a delta has run. While false, a snapshot
   * that carries every subscribed group may move the cursor to its end (a
   * launch). No SSE frame ever moves the cursor (see applySseFrame). */
  caughtUp: boolean
  /** The workspace data epoch the local caches hold rows from ('' when none
   * is known). The server moves it when the workspace's data is replaced (an
   * archive import gives every row a new id); `/sync/schema` and every delta
   * carry the current one, and a different one wipes every local cache of the
   * workspace. Not `pool.currentEpoch()`, which counts tear-downs. */
  workspaceEpoch: string
  /** The database instance id hydrate() fenced on ('' when the server
   * reported none), kept so a resync can write it into the reopened cache. */
  instanceId: string
  /** How old a group's snapshot may grow, in seconds, before it is taken
   * again (0: never), as the server last sent it; null until a server has,
   * which a 1.1 server never does (see snapshotMaxAgeSecs). */
  snapshotMaxAgeSecs: number | null
  /** One token per bootstrap streaming on the `keepCursor` path. While any
   * is held, live events apply their rows but leave the cursor alone, so the
   * delta that closes the bootstrap replays them over its rows. A tear-down
   * replaces the set, so a late release can't touch the next workspace's. */
  cursorHolds: Set<object>
  /** Groups a bootstrap is pending or streaming for, with how many. A
   * refresh skips them rather than start a second snapshot. Replaced on
   * tear-down like `cursorHolds`. */
  bootstrapping: Map<string, number>
  /** Sync ids of live events observers were told about ahead of the cursor
   * (which no live frame moves). The delta that later replays them applies
   * them again but tells observers only once, and forgets each it replayed.
   * Bounded; emptied when no group is subscribed.
   * INTERIM(per-row versions in the pool): it exists because applying an event twice isn't idempotent for
   * observers. Once each pooled row keeps the sync id it was last written at,
   * a replayed event is recognised as old and this set goes. */
  notifiedAhead: Set<number>
  /** Set when the server said the cursor is past what it can replay (or the
   * workspace's data was replaced), until a snapshot sets a new one. No delta
   * is asked for from such a cursor: the poll retries the resync instead,
   * and a cursor hold's closing replay is skipped. */
  cursorExpired: boolean
  /** Bumped by a resync and a tear-down. A bootstrap streaming under an
   * older generation read a snapshot from before them and stops. */
  streamGeneration: number
  /** Subscribed groups whose snapshot didn't complete when they were brought
   * current (a cut stream, a failed request), with when it was last tried
   * (performance.now). The poll tries them again; `subscribe` alone would
   * not, the group being subscribed already. Replaced on tear-down. */
  snapshotsOwed: Map<string, number>
  /** Subscribed groups this session has brought current: a snapshot of them
   * completed, or a delta caught their cached rows up. Read by the group load
   * state (see loadState.ts). Replaced on tear-down. */
  loadedGroups: Set<string>
  /** Warm-cached groups waiting for a delta to catch their cached rows up;
   * the next delta that gets through moves them to `loadedGroups`. */
  catchingUp: Set<string>
}

export const state: LifecycleState = {
  handle: null,
  schemaHash: '',
  pollTimer: null,
  memoryOnly: false,
  resyncing: false,
  openArgs: null,
  caughtUp: false,
  workspaceEpoch: '',
  instanceId: '',
  snapshotMaxAgeSecs: null,
  cursorHolds: new Set(),
  bootstrapping: new Map(),
  notifiedAhead: new Set(),
  cursorExpired: false,
  streamGeneration: 0,
  snapshotsOwed: new Map(),
  loadedGroups: new Set(),
  catchingUp: new Set(),
}

/** Bumped whenever something a group's load state derives from changes
 * (see loadState.ts); `caughtUp` is reactive on its own. */
const loadTickRef = ref(0)
export const loadTick = readonly(loadTickRef)
export function noteLoadChange(): void {
  loadTickRef.value++
}

/** Waiting for an expired cursor to settle (see whenCursorSettles). */
let cursorWaiters: Array<() => void> = []

/**
 * Resolves once the cursor is no longer expired, or the resync meant to
 * replace it has ended without doing so (the caller checks which), or the
 * runtime is torn down. At once when it isn't expired.
 */
export function whenCursorSettles(): Promise<void> {
  if (!state.cursorExpired) return Promise.resolve()
  return new Promise((resolve) => cursorWaiters.push(resolve))
}

/** Wake everything waiting in whenCursorSettles. */
export function settleCursorWaiters(): void {
  const waiting = cursorWaiters
  cursorWaiters = []
  for (const resolve of waiting) resolve()
}

/** Waiting for the next bootstrap or resync to end (see nextSyncSettle). */
let settleWaiters: Array<() => void> = []

/** Resolves the next time a bootstrap or resync ends, or the runtime is torn
 * down. The caller checks again whether what it waits for is over. */
export function nextSyncSettle(): Promise<void> {
  return new Promise((resolve) => settleWaiters.push(resolve))
}

/** A bootstrap or resync ended, or the runtime was torn down: wake
 * everything waiting in nextSyncSettle. */
export function announceSyncSettle(): void {
  const waiting = settleWaiters
  settleWaiters = []
  for (const resolve of waiting) resolve()
}

/** Whether a `keepCursor` bootstrap is streaming (see `cursorHolds`). */
export function cursorHeld(): boolean {
  return state.cursorHolds.size > 0
}

/** Memory-only counts as hydrated (it still bootstraps and serves; only
 *  warm-start persistence is lost). Gating subscribe/runBootstrap/pullDelta on
 *  `state.handle` alone stranded memory-only groups empty until a force-quit. */
export function isHydrated(): boolean {
  return state.handle !== null || state.memoryOnly
}

/** A workspace-scoped fetch (bootstrap/delta) may only fire once the runtime is
 *  hydrated AND a workspace is selected. `workspaceReady()` is the same gate the
 *  Colada queries use (true in host mode, or once the path-mode slug is set);
 *  without it the sync engine sends header-less requests that fail 400
 *  NoWorkspaceSelected, the 10s delta poll spamming them all session.
 *  And only while there is a session: once a refresh is refused, each poll
 *  would otherwise 401 and ask the server for a refresh again, every 10s,
 *  until something tore the runtime down. A sign-in resumes it. */
export function canFetchWorkspace(): boolean {
  return isHydrated() && workspaceReady() && !sessionGone()
}

/**
 * Whether the pool reflects the server: a bootstrap or delta catch-up has
 * completed since the runtime opened. False after a network failure, when
 * an empty pool means "unknown", not "nothing there". Reactive, because a
 * `subscribe` before the runtime is hydrated returns at once and the
 * bootstrap it queued completes later.
 */
const caughtUpRef = ref(false)
export const caughtUp = readonly(caughtUpRef)
export function setCaughtUp(v: boolean): void {
  state.caughtUp = v
  caughtUpRef.value = v
}
