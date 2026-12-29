import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/test/mountWithProviders'

const updateUser = vi.fn()
vi.mock('@/services/userService', () => ({ default: { updateUser: (...a: unknown[]) => updateUser(...a) } }))
const getSetup = vi.fn()
const markWorkspaceDone = vi.fn()
vi.mock('@nosdesk/core/services/setupService', () => ({
  setupService: { get: () => getSetup(), markWorkspaceDone: () => markWorkspaceDone() },
}))

import {
  carryOverLegacySetupFlowMark,
  forgetWorkspacePart,
  recordWorkspaceSetUp,
  workspacePartOffered,
  hasLegacySetupFlowMark,
  recordSetupFlowDone,
  shouldOfferSetupFlow,
  type SetupFlowPerson,
} from '../setupFlowState'

const person = (over: Partial<SetupFlowPerson> = {}): SetupFlowPerson => ({
  uuid: 'p-1',
  setup_flow_pending: true,
  workspace_role: 'agent',
  ...over,
})

beforeEach(() => {
  updateUser.mockReset()
  updateUser.mockResolvedValue({ uuid: 'p-1' })
  getSetup.mockReset()
  markWorkspaceDone.mockReset()
  markWorkspaceDone.mockResolvedValue('2026-12-30T00:00:00Z')
})
afterEach(() => {
  localStorage.clear()
  forgetWorkspacePart()
})

describe('who is offered the setup flow', () => {
  it('a staff member whose account says it is still to come', () => {
    expect(shouldOfferSetupFlow(person())).toBe(true)
    expect(shouldOfferSetupFlow(person({ workspace_role: 'owner' }))).toBe(true)
  })

  it('nobody whose account has it done, or whose session says nothing', () => {
    expect(shouldOfferSetupFlow(person({ setup_flow_pending: false }))).toBe(false)
    expect(shouldOfferSetupFlow(person({ setup_flow_pending: undefined }))).toBe(false)
  })

  it('never a requester', () => {
    expect(shouldOfferSetupFlow(person({ workspace_role: 'member' }))).toBe(false)
  })

  it('not someone who left it in this browser on an earlier build', () => {
    localStorage.setItem('nosdesk-setup-flow:acme:p-1', '2026-12-23T09:00:00Z')
    expect(shouldOfferSetupFlow(person())).toBe(false)
    expect(shouldOfferSetupFlow(person({ uuid: 'p-2' }))).toBe(true)
  })
})

describe('finishing or leaving it', () => {
  it('is recorded on the account, and stops the offer at once', async () => {
    const p = person()
    await recordSetupFlowDone(p)
    expect(updateUser).toHaveBeenCalledWith('p-1', { setup_flow_done: true })
    expect(p.setup_flow_pending).toBe(false)
    expect(shouldOfferSetupFlow(p)).toBe(false)
    expect(hasLegacySetupFlowMark('p-1')).toBe(false)
  })

  it('is kept in this browser when the account write fails', async () => {
    updateUser.mockResolvedValue(null)
    await recordSetupFlowDone(person())
    expect(hasLegacySetupFlowMark('p-1')).toBe(true)
    // A fresh session that still says pending isn't offered it here.
    expect(shouldOfferSetupFlow(person())).toBe(false)
  })
})

describe('the earlier browser marker', () => {
  it('is carried up to the account once, then cleared', async () => {
    localStorage.setItem('nosdesk-setup-flow:acme:p-1', '2026-12-23T09:00:00Z')
    const p = person()
    carryOverLegacySetupFlowMark(p)
    await vi.waitFor(() => expect(hasLegacySetupFlowMark('p-1')).toBe(false))
    expect(updateUser).toHaveBeenCalledTimes(1)
    expect(p.setup_flow_pending).toBe(false)
    carryOverLegacySetupFlowMark(p)
    expect(updateUser).toHaveBeenCalledTimes(1)
  })

  it('is left alone when there is none, or the account already has it done', () => {
    carryOverLegacySetupFlowMark(person())
    localStorage.setItem('nosdesk-setup-flow:acme:p-1', 'x')
    carryOverLegacySetupFlowMark(person({ setup_flow_pending: false }))
    expect(updateUser).not.toHaveBeenCalled()
  })
})

describe('the workspace part', () => {
  const state = (over: Record<string, unknown> = {}) => ({ untouched: true, workspace_setup_at: null, ...over })

  it('is offered to an admin of an untouched workspace nobody has walked', async () => {
    getSetup.mockResolvedValue(state())
    expect(await workspacePartOffered('acme')).toBe(true)
  })

  it('is not offered once walked, or once the workspace is in use, and Setup is not asked again', async () => {
    getSetup.mockResolvedValue(state({ workspace_setup_at: '2026-12-29T09:00:00Z' }))
    expect(await workspacePartOffered('acme')).toBe(false)
    getSetup.mockResolvedValue(state({ untouched: false }))
    expect(await workspacePartOffered('busy')).toBe(false)
    expect(await workspacePartOffered('acme')).toBe(false)
    forgetWorkspacePart()
    expect(await workspacePartOffered('acme')).toBe(false)
    expect(getSetup).toHaveBeenCalledTimes(2)
  })

  it('stops being offered here as soon as it is stamped', async () => {
    getSetup.mockResolvedValue(state())
    await recordWorkspaceSetUp('acme')
    expect(markWorkspaceDone).toHaveBeenCalledTimes(1)
    expect(await workspacePartOffered('acme')).toBe(false)
    expect(getSetup).not.toHaveBeenCalled()
  })

  it('offers nothing when Setup cannot be read', async () => {
    getSetup.mockRejectedValue(new Error('403'))
    expect(await workspacePartOffered('acme')).toBe(false)
  })
})
