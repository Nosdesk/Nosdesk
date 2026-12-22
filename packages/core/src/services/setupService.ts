import apiClient from '../apiClient'

/** How Setup knows what a section says: the product saw it happen, or it is
 *  set up with nothing seen yet. */
export type SetupEvidence = 'observed' | 'not_checked'

/** One address customers can write to. */
export interface SetupAddress {
  /** Null for the workspace's own address before its first message makes the
   *  channel that receives it. */
  channel_id: number | null
  kind: 'managed' | 'forward' | 'imap' | 'other'
  name: string | null
  address: string | null
  enabled: boolean
  last_received_at: string | null
}

/** Who a new request goes to. Channels carry their own answer from O2. */
export type SetupNewMailGoesTo = { kind: 'triage' }

export type SetupDelivery = 'in_app' | 'email' | 'push'

/** `GET /api/admin/setup`: the workspace as Setup shows it, facts only. */
export interface SetupState {
  /** No tickets and nothing imported. */
  untouched: boolean
  email: {
    addresses: SetupAddress[]
    /** Null when outgoing mail would wait for a sending address. */
    sends_from: string | null
    sending_mode: 'fallback' | 'verified_domain' | 'smtp_relay'
    domain_verified: boolean
    last_received_at: string | null
    last_sent_at: string | null
    new_mail_goes_to: SetupNewMailGoesTo
    can_forward: boolean
    evidence: SetupEvidence
  }
  notifications: {
    /** How a new request reaches a staff member who hasn't chosen. */
    new_request_delivery: SetupDelivery[]
    staff: number
    evidence: SetupEvidence
  }
  mobile_app: {
    /** The viewer's phones with the app, by platform (`ios`, `android`). */
    devices: string[]
  }
  team: {
    staff_count: number
    /** The first few staff, oldest first. */
    staff: { uuid: string; name: string }[]
    pending_invites: number
    oldest_invite_at: string | null
  }
  regional: {
    language: string
    time_zone: string
    country: string | null
    currency: string | null
    confirmed_at: string | null
  }
  features: {
    /** Areas tucked away, by key. */
    tucked: string[]
    sla_on: boolean
  }
  request_form: {
    enabled: boolean
    email_verification: boolean
  }
  portal_sign_in: {
    /** Requester sign-in providers that are on, by button label. */
    providers: string[]
  }
  imports: {
    completed: number
    last_completed_at: string | null
  }
  checked_at: string
}

export const setupService = {
  async get(): Promise<SetupState> {
    const { data } = await apiClient.get<SetupState>('/admin/setup')
    return data
  },
}
