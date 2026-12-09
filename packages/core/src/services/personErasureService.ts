// Erasing a person from the workspace: a workspace admin's action on one of
// the workspace's contacts. Their identity goes at once; what they wrote stays,
// unlinked from them.
import apiClient from '../apiClient'

/** Why a person can't be erased here. */
export type ErasureRefusal = 'account' | 'named_elsewhere' | 'absorbed' | 'already_erased' | 'held'

/** What an erasure keeps or deletes of the tickets the person requested. */
export type RequestedTicketsChoice = 'keep' | 'delete'

export interface ErasurePreview {
  tickets_requested: number
  open_tickets_requested: number
  comments: number
  attachments: number
  addresses: number
  sessions: number
  requested_tickets: RequestedTicketsChoice
}

export interface ErasureHold {
  user_uuid: string
  reason: string
  placed_by: string | null
  placed_at: string
}

export interface ErasureCheck {
  refusal: ErasureRefusal | null
  preview: ErasurePreview | null
  hold: ErasureHold | null
}

export interface CertificateLine {
  item: string
  count: number
  reason?: string
}

/** What an erasure did, with no identity in it. */
export interface ErasureCertificate {
  engine_version: number
  scope: string
  basis: string
  erased_at: string
  erased: CertificateLine[]
  kept: CertificateLine[]
  not_reached: string[]
}

export interface ErasureRecord {
  id: number
  erased_at: string
  basis: 'workspace_action' | 'retention'
  actor_uuid: string | null
  certificate: ErasureCertificate
}

export interface ErasureSettings {
  requested_tickets: RequestedTicketsChoice
}

export const personErasureService = {
  /** What erasing the person would do, or why it can't happen. */
  async check(uuid: string): Promise<ErasureCheck> {
    const { data } = await apiClient.get<ErasureCheck>(`/users/${uuid}/erasure`)
    return data
  },
  /** Erase the person now. The session must have confirmed it's the caller
   * (ConfirmIdentity) first. */
  async erase(uuid: string): Promise<{ id: number; certificate: ErasureCertificate }> {
    const { data } = await apiClient.post<{ id: number; certificate: ErasureCertificate }>(
      `/users/${uuid}/erasure`,
      {},
    )
    return data
  },
  async placeHold(uuid: string, reason: string): Promise<ErasureHold> {
    const { data } = await apiClient.put<ErasureHold>(`/users/${uuid}/erasure-hold`, { reason })
    return data
  },
  async releaseHold(uuid: string): Promise<void> {
    await apiClient.delete(`/users/${uuid}/erasure-hold`)
  },
  async list(): Promise<ErasureRecord[]> {
    const { data } = await apiClient.get<ErasureRecord[]>('/admin/erasures')
    return data
  },
  async getSettings(): Promise<ErasureSettings> {
    const { data } = await apiClient.get<ErasureSettings>('/admin/erasure-settings')
    return data
  },
  async saveSettings(settings: ErasureSettings): Promise<ErasureSettings> {
    const { data } = await apiClient.put<ErasureSettings>('/admin/erasure-settings', settings)
    return data
  },
}
