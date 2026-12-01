import apiClient from '../apiClient'

/** A switchable feature's key, as the server's registry names it. */
export type WorkspaceFeatureKey =
  | 'sla'
  | 'projects'
  | 'assets'
  | 'docs'
  | 'sizes'
  | 'recurrence'
  | 'costs'
  /** Only from a server with location on (`LOCATION_ENABLED`). */
  | 'maps'
  | 'places'

/** `shown` (for an engine, on), `tucked` (an area put aside) or `off` (an
 *  engine stopped). */
export type WorkspaceFeatureState = 'shown' | 'tucked' | 'off'

export interface AdminWorkspaceFeature {
  key: WorkspaceFeatureKey
  /** An area is shown or tucked away; an engine is on or off. */
  kind: 'area' | 'engine'
  state: WorkspaceFeatureState
  default: WorkspaceFeatureState
  states: WorkspaceFeatureState[]
  /** When and by whom the choice was made; null on the default. */
  updated_at: string | null
  updated_by: string | null
}

export interface AdminWorkspaceFeatures {
  features: AdminWorkspaceFeature[]
  prompts: {
    /** SLA is on and times every ticket against the Default policy as it
     *  was seeded (4 h and 24 h, Monday to Friday 9 to 5 UTC). */
    sla_default_untouched: boolean
  }
}

export const workspaceFeaturesService = {
  async getAdmin(): Promise<AdminWorkspaceFeatures> {
    const { data } = await apiClient.get<AdminWorkspaceFeatures>('/admin/workspace/features')
    return data
  },

  async set(
    feature: WorkspaceFeatureKey,
    state: WorkspaceFeatureState,
  ): Promise<AdminWorkspaceFeatures> {
    const { data } = await apiClient.patch<AdminWorkspaceFeatures>('/admin/workspace/features', {
      feature,
      state,
    })
    return data
  },
}
