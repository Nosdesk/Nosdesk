import { describe, expect, it } from 'vitest'
import type { SetupState } from '@nosdesk/core/services/setupService'
import { bodyKeyOf, pendingKeyOf, pendingSteps, personalSteps, stepById, stepsFor, titleKeyOf, workspaceSteps, SETUP_FLOW_STEPS, type SetupFlowFacts } from '../setupFlowSteps'

function setupState(over: Partial<{ untouched: boolean; setUpAt: string | null; devices: string[]; received: string | null; staff: number; invites: number }> = {}): SetupState {
  return {
    untouched: over.untouched ?? true,
    workspace_setup_at: over.setUpAt ?? null,
    email: {
      addresses: [],
      sends_from: null,
      sending_mode: 'fallback',
      domain_verified: false,
      last_received_at: over.received ?? null,
      last_sent_at: null,
      new_mail_goes_to: { kind: 'triage' },
      can_forward: true,
      evidence: 'not_checked',
    },
    notifications: { new_request_delivery: ['email'], staff: 1, evidence: 'not_checked' },
    mobile_app: { devices: over.devices ?? [] },
    team: { staff_count: over.staff ?? 1, staff: [], pending_invites: over.invites ?? 0, oldest_invite_at: null },
    regional: { language: 'en-US', time_zone: 'UTC', country: null, currency: null, confirmed_at: null },
    features: { tucked: [], sla_on: false },
    request_form: { enabled: false, email_verification: false },
    portal_sign_in: { providers: [] },
    imports: { completed: 0, last_completed_at: null },
    checked_at: '2026-12-23T00:00:00Z',
  }
}

const facts = (over: Partial<SetupFlowFacts> = {}): SetupFlowFacts => ({
  isAdmin: false,
  personalPending: true,
  inApp: false,
  notificationPermission: 'default',
  setup: null,
  ...over,
})

const ids = (steps: { id: string }[]) => steps.map((s) => s.id)

describe('the steps a person walks', () => {
  it('are the personal essentials and the areas for staff', () => {
    expect(ids(stepsFor(facts()))).toEqual(['language', 'look', 'notifications', 'phone', 'areas'])
  })

  it('add the workspace essentials for an admin of an untouched workspace, and leave the first ticket and the areas to Home\'s welcome', () => {
    expect(ids(stepsFor(facts({ isAdmin: true, setup: setupState() })))).toEqual([
      'language', 'look', 'notifications', 'phone', 'team', 'bring-data',
    ])
  })

  it('keep the areas for an admin who joins a workspace that is already in use, since no welcome follows', () => {
    expect(ids(stepsFor(facts({ isAdmin: true, setup: setupState({ untouched: false }) })))).toEqual([
      'language', 'look', 'notifications', 'phone', 'areas',
    ])
  })

  it('leave the workspace essentials out once the workspace has been used', () => {
    expect(ids(stepsFor(facts({ isAdmin: true, setup: setupState({ untouched: false }) })))).not.toContain('requests')
  })

  it('leave out the browser and phone steps inside the app', () => {
    const steps = ids(stepsFor(facts({ inApp: true })))
    expect(steps).not.toContain('notifications')
    expect(steps).not.toContain('phone')
  })

  it('leave out notifications where the browser has none', () => {
    expect(ids(stepsFor(facts({ notificationPermission: 'unsupported' })))).not.toContain('notifications')
  })
})

describe('the two parts', () => {
  const SET_UP = '2026-12-29T09:00:00Z'
  const PERSONAL = ['language', 'look', 'notifications', 'phone']

  it('the first admin of a fresh workspace walks their own part, then the workspace part, and Home welcomes them after', () => {
    const f = facts({ isAdmin: true, setup: setupState() })
    expect(ids(stepsFor(f))).toEqual([...PERSONAL, 'team', 'bring-data'])
    expect(bodyKeyOf(stepById('areas')!, f)).toBe('setup-flow-areas-body')
  })

  it('a second admin after the workspace part was walked walks only their own part and the areas, told it is set up', () => {
    const f = facts({ isAdmin: true, setup: setupState({ setUpAt: SET_UP }) })
    expect(ids(stepsFor(f))).toEqual([...PERSONAL, 'areas'])
    expect(workspaceSteps(f)).toEqual([])
    expect(bodyKeyOf(stepById('areas')!, f)).toBe('setup-flow-areas-body-set-up')
  })

  it('an agent walks only their own part and the areas, whatever the workspace', () => {
    for (const setup of [null, setupState(), setupState({ setUpAt: SET_UP })]) {
      const f = facts({ setup })
      expect(ids(stepsFor(f))).toEqual([...PERSONAL, 'areas'])
      expect(bodyKeyOf(stepById('areas')!, f)).toBe('setup-flow-areas-body')
    }
  })

  it('a second admin of an untouched workspace before anyone walked it is offered the workspace part: whoever gets there first', () => {
    const f = facts({ isAdmin: true, setup: setupState({ staff: 2 }) })
    expect(ids(workspaceSteps(f))).toEqual(['team', 'bring-data'])
    expect(ids(stepsFor(f))).toEqual([...PERSONAL, 'team', 'bring-data'])
  })

  it('either part runs alone: the workspace part for an admin whose own part is done, and nothing of theirs again', () => {
    const f = facts({ isAdmin: true, personalPending: false, setup: setupState() })
    expect(ids(stepsFor(f))).toEqual(['team', 'bring-data'])
    const settled = facts({ personalPending: false })
    expect(ids(stepsFor(settled))).toEqual(['areas'])
    expect(ids(personalSteps(settled))).toEqual(PERSONAL)
  })
})

describe('Finish setting up', () => {
  it('lists only what is still open, from real state', () => {
    expect(ids(pendingSteps(facts({ isAdmin: true, setup: setupState() })))).toEqual([
      'notifications', 'phone', 'requests', 'team',
    ])
  })

  it('still lists the workspace facts that are open after another admin walked that part', () => {
    const f = facts({ isAdmin: true, setup: setupState({ setUpAt: '2026-12-29T09:00:00Z' }) })
    expect(ids(pendingSteps(f))).toEqual(['notifications', 'phone', 'requests', 'team'])
  })

  it('drops each row when the thing it names is true', () => {
    const done = setupState({ devices: ['ios'], received: '2026-12-22T10:00:00Z', invites: 1 })
    expect(ids(pendingSteps(facts({ isAdmin: true, setup: done })))).toEqual([])
  })

  it('treats allowed browser notifications as reaching the person', () => {
    expect(ids(pendingSteps(facts({ notificationPermission: 'granted' })))).toEqual([])
  })

  it('never claims a staff member has no phone, since only Setup knows', () => {
    expect(ids(pendingSteps(facts()))).toEqual(['notifications'])
  })

  it('never lists the choices that have a fine default or would be nagging', () => {
    const never = SETUP_FLOW_STEPS.filter((s) => !s.pending).map((s) => s.id)
    expect(never).toEqual(['language', 'look', 'bring-data', 'areas'])
  })
})

describe('where requests arrive', () => {
  const requests = stepById('requests')!
  const withAddress = (): SetupState => {
    const s = setupState()
    s.email.addresses = [{ channel_id: 1, kind: 'managed', name: null, address: 'help@acme.example', enabled: true, last_received_at: null }]
    return s
  }

  it('asks to send yourself a ticket when there is an address to write to', () => {
    const f = facts({ isAdmin: true, setup: withAddress() })
    expect(bodyKeyOf(requests, f)).toBe('setup-flow-requests-body')
    expect(pendingKeyOf(requests, f)).toBe('setup-flow-requests-pending')
  })

  it('asks where customers email you when no address receives mail yet', () => {
    const f = facts({ isAdmin: true, setup: setupState() })
    expect(bodyKeyOf(requests, f)).toBe('setup-flow-requests-body-no-address')
    expect(pendingKeyOf(requests, f)).toBe('setup-flow-requests-pending-no-address')
  })
})

describe('hearing about things', () => {
  const notifications = stepById('notifications')!

  it('tells an admin about new requests, which page owners and admins', () => {
    const f = facts({ isAdmin: true, setup: setupState() })
    expect(titleKeyOf(notifications, f)).toBe('setup-flow-notifications-title')
    expect(bodyKeyOf(notifications, f)).toBe('setup-flow-notifications-body')
    expect(pendingKeyOf(notifications, f)).toBe('setup-flow-notifications-pending')
  })

  it('tells an agent about their own tickets, since new requests page owners and admins only', () => {
    const f = facts()
    expect(titleKeyOf(notifications, f)).toBe('setup-flow-notifications-title-agent')
    expect(bodyKeyOf(notifications, f)).toBe('setup-flow-notifications-body-agent')
    expect(pendingKeyOf(notifications, f)).toBe('setup-flow-notifications-pending-agent')
  })
})
