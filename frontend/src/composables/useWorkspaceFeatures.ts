/**
 * The workspace's shape: how present each switchable feature is, as its
 * admins chose. The server resolves it (`repository::workspace_features`)
 * and sends the map in the bootstrap `__meta__` and on every delta, so a
 * change reaches running clients within one poll.
 *
 * Two kinds of feature. An area (projects, assets, docs, sizes, recurrence,
 * costs, places) is `shown` or `tucked`; tucked changes chrome only. An engine
 * (SLA, maps) is `shown`, meaning on, or `off`. Off stops the engine on the
 * server.
 *
 * `maps` and `places` come only from a server whose operator turned location
 * on (`LOCATION_ENABLED`). Without them the map is off and places tucked away.
 *
 * Lives beside `useWorkspaceCapabilities`, not inside it: capabilities say
 * whether a feature has anything to show (SLA needs a policy) or who may see
 * it; shape says how present an admin wants it. SLA chrome reads
 * `slaEnabled`, which the server derives from both.
 */
import { computed, readonly, ref, type ComputedRef, type Ref } from 'vue'

export type FeatureKey =
  | 'sla'
  | 'projects'
  | 'assets'
  | 'docs'
  | 'sizes'
  | 'recurrence'
  | 'costs'
  | 'maps'
  | 'places'
export type FeatureState = 'shown' | 'tucked' | 'off'
export type FeatureMap = Record<FeatureKey, FeatureState>

/** The server's defaults: what a workspace with no choices has. `maps` and
 * `places` hold what a server that doesn't offer them means: the map off,
 * places tucked away. */
export const FEATURE_DEFAULTS: Readonly<FeatureMap> = Object.freeze({
  sla: 'shown',
  projects: 'shown',
  assets: 'shown',
  docs: 'shown',
  sizes: 'shown',
  recurrence: 'shown',
  costs: 'tucked',
  maps: 'off',
  places: 'tucked',
})

const STATES: ReadonlySet<string> = new Set<FeatureState>(['shown', 'tucked', 'off'])

const state: Ref<FeatureMap> = ref({ ...FEATURE_DEFAULTS })

/** Apply the map from the bootstrap meta or a delta. Absent (an older
 * backend, or a failed probe) keeps the current map; a key the server
 * doesn't send keeps its default; a value this build doesn't know is
 * ignored. */
export function applyWorkspaceFeatures(features: Partial<Record<string, string>> | undefined): void {
  if (!features) return
  const next: FeatureMap = { ...FEATURE_DEFAULTS }
  for (const key of Object.keys(FEATURE_DEFAULTS) as FeatureKey[]) {
    const value = features[key]
    if (value && STATES.has(value)) next[key] = value as FeatureState
  }
  const current = state.value
  if ((Object.keys(next) as FeatureKey[]).every((k) => next[k] === current[k])) return
  state.value = next
}

/** Back to the defaults, when the user logs out or switches workspace. */
export function resetWorkspaceFeatures(): void {
  state.value = { ...FEATURE_DEFAULTS }
}

export interface UseWorkspaceFeatures {
  /** The feature's state. */
  stateOf: (key: FeatureKey) => FeatureState
  /** Shown (for an engine, on). */
  isShown: (key: FeatureKey) => boolean
  isTucked: (key: FeatureKey) => boolean
  isOff: (key: FeatureKey) => boolean
  features: Readonly<Ref<Readonly<FeatureMap>>>
  /** SLA's engine runs. Chrome reads `slaEnabled` from the capabilities,
   * which also needs a policy. */
  slaOn: ComputedRef<boolean>
}

export function useWorkspaceFeatures(): UseWorkspaceFeatures {
  const stateOf = (key: FeatureKey): FeatureState => state.value[key]
  return {
    stateOf,
    isShown: (key) => stateOf(key) === 'shown',
    isTucked: (key) => stateOf(key) === 'tucked',
    isOff: (key) => stateOf(key) === 'off',
    features: readonly(state),
    slaOn: computed(() => state.value.sla !== 'off'),
  }
}
