/**
 * Reactive workspace-level capability flags. Populated from the
 * bootstrap meta header during sync lifecycle and read by any
 * UI component that needs to know "is this feature in play for
 * this workspace?"
 *
 * Module-scoped state (one workspace per session in this app),
 * exposed via a composable so consumers compose with
 * computed / watchers without reaching into the singleton
 * directly. Defaults to all-disabled until bootstrap arrives —
 * the right safe default (the UI starts quiet, then lights up
 * features as the meta header confirms them).
 *
 * The product principle this implements: "doesn't get in the
 * way if you don't need it." A small business with no SLA
 * policies should never see SLA chrome — no filter chip, no
 * default column, no summary segment. They opt in by creating
 * a policy in the admin UI; bootstrap re-runs and the chrome
 * lights up.
 */
import { computed, readonly, ref, type ComputedRef, type Ref } from 'vue'

interface CapabilityState {
  slaEnabled: boolean
  approvalsEnabled: boolean
  approvalsHeld: boolean
  /** The viewer sees the workspace's assets: staff always, a requester
   * unless the workspace shows requesters none. On by default, so staff
   * never lose asset chrome while the first sync is in flight. */
  assetsVisible: boolean
  /** The viewer sees a live site: the Sites tree, site pages and sites in
   * pickers appear. */
  hasSites: boolean
  /** The viewer sees a live location inside a live site. */
  hasSiteLocations: boolean
  /** The viewer sees a ticket's place: the Jobs segment and place counts
   * appear. */
  hasTicketPlaces: boolean
  /** The viewer sees a live client: client labels appear. A requester sees
   * their own. */
  hasClients: boolean
  /** The viewer sees a stand-in, live or ended: the Stand-ins chip on
   * timelines appears. */
  hasStandins: boolean
}

const DEFAULT_STATE: CapabilityState = {
  slaEnabled: false,
  approvalsEnabled: false,
  approvalsHeld: false,
  assetsVisible: true,
  hasSites: false,
  hasSiteLocations: false,
  hasTicketPlaces: false,
  hasClients: false,
  hasStandins: false,
}

const state: Ref<CapabilityState> = ref({ ...DEFAULT_STATE })

/** Called by sync/lifecycle.ts when the bootstrap header lands.
 * Pass the meta object verbatim — undefined fields fall back to
 * the safe default (feature off). */
export function applyWorkspaceCapabilities(meta: {
  sla_enabled?: boolean
  approvals_enabled?: boolean
  approvals_held?: boolean
  assets_visible?: boolean
  has_sites?: boolean
  has_site_locations?: boolean
  has_ticket_places?: boolean
  has_clients?: boolean
  has_standins?: boolean
}): void {
  const next: CapabilityState = {
    slaEnabled: meta.sla_enabled ?? false,
    approvalsEnabled: meta.approvals_enabled ?? false,
    approvalsHeld: meta.approvals_held ?? false,
    // Absent only from an older backend, which shows everyone assets.
    assetsVisible: meta.assets_visible ?? true,
    hasSites: meta.has_sites ?? false,
    hasSiteLocations: meta.has_site_locations ?? false,
    hasTicketPlaces: meta.has_ticket_places ?? false,
    hasClients: meta.has_clients ?? false,
    hasStandins: meta.has_standins ?? false,
  }
  // Flags now arrive on every delta poll; only swap the ref when a flag
  // actually changed so watchers don't fire every 10 seconds.
  if (
    next.slaEnabled === state.value.slaEnabled &&
    next.approvalsEnabled === state.value.approvalsEnabled &&
    next.approvalsHeld === state.value.approvalsHeld &&
    next.assetsVisible === state.value.assetsVisible &&
    next.hasSites === state.value.hasSites &&
    next.hasSiteLocations === state.value.hasSiteLocations &&
    next.hasTicketPlaces === state.value.hasTicketPlaces &&
    next.hasClients === state.value.hasClients &&
    next.hasStandins === state.value.hasStandins
  )
    return
  state.value = next
}

/** Reset to defaults — used when the user logs out or switches
 * workspaces. The next bootstrap will re-populate. */
export function resetWorkspaceCapabilities(): void {
  state.value = { ...DEFAULT_STATE }
}

export interface UseWorkspaceCapabilities {
  /** True when the workspace has at least one SLA policy
   * configured. False otherwise. */
  slaEnabled: ComputedRef<boolean>
  /** Some request type needs approval. */
  approvalsEnabled: ComputedRef<boolean>
  /** Requests waiting for approval stay out of the working queues. */
  approvalsHeld: ComputedRef<boolean>
  /** The viewer sees the workspace's assets. */
  assetsVisible: ComputedRef<boolean>
  /** The viewer sees a live site. */
  hasSites: ComputedRef<boolean>
  /** The viewer sees a live location inside a live site. */
  hasSiteLocations: ComputedRef<boolean>
  /** The viewer sees a ticket's place. */
  hasTicketPlaces: ComputedRef<boolean>
  /** The viewer sees a live client. */
  hasClients: ComputedRef<boolean>
  /** The viewer sees a stand-in. */
  hasStandins: ComputedRef<boolean>
  /** Read-only access to the underlying state for cases that
   * need to watch / react to multi-flag changes at once. */
  capabilities: Readonly<Ref<Readonly<CapabilityState>>>
}

export function useWorkspaceCapabilities(): UseWorkspaceCapabilities {
  return {
    slaEnabled: computed(() => state.value.slaEnabled),
    approvalsEnabled: computed(() => state.value.approvalsEnabled),
    approvalsHeld: computed(() => state.value.approvalsHeld),
    assetsVisible: computed(() => state.value.assetsVisible),
    hasSites: computed(() => state.value.hasSites),
    hasSiteLocations: computed(() => state.value.hasSiteLocations),
    hasTicketPlaces: computed(() => state.value.hasTicketPlaces),
    hasClients: computed(() => state.value.hasClients),
    hasStandins: computed(() => state.value.hasStandins),
    capabilities: readonly(state),
  }
}
