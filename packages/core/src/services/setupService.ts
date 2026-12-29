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

/** A rule, by name. */
export interface SetupRuleRef {
  id: number
  name: string
}

/** Why a routing rule's newest failure happened: its team has no one who can
 *  work tickets, the person it names can't be assigned tickets, or something
 *  Rule activity explains. */
export type SetupRuleFailureReason = 'no_assignable_team_member' | 'ineligible_assignee' | 'other'

/** A live rule that routes new requests, and whether it couldn't assign some
 *  in the last 7 days. */
export interface SetupRoutingRule extends SetupRuleRef {
  failed_recently: { count: number; reason: SetupRuleFailureReason } | null
}

/** What happens to the next new request, read from the live rules: it waits
 *  in Triage, or rules route it (whatever they don't assign waits in Triage).
 *  Rules in dry run are listed as trying out, never as routing. */
export type SetupNewMailGoesTo =
  | { kind: 'triage'; trying_out: SetupRuleRef[] }
  | { kind: 'rules'; rules: SetupRoutingRule[]; trying_out: SetupRuleRef[] }

export type SetupDelivery = 'in_app' | 'email' | 'push'

/** `GET /api/admin/setup`: the workspace as Setup shows it, facts only. */
export interface SetupState {
  /** No tickets and nothing imported. */
  untouched: boolean
  /** When the first admin finished or left the workspace part of the setup
   *  flow; null until then. Absent from an answer cached before it existed. */
  workspace_setup_at?: string | null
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
  /** Records that an admin finished or left the workspace part of the setup
   *  flow. The first stamp stays; the answer is it. */
  async markWorkspaceDone(): Promise<string> {
    const { data } = await apiClient.post<{ workspace_setup_at: string }>('/admin/setup/workspace-done')
    return data.workspace_setup_at
  },
}
