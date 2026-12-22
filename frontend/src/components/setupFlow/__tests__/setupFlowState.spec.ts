import { afterEach, describe, expect, it } from 'vitest'
import '@/test/mountWithProviders'
import { markSetupFlowLeft, shouldOfferSetupFlow } from '../setupFlowState'

const now = new Date('2026-12-23T09:00:00Z')
const person = (over: Record<string, unknown> = {}) => ({
  uuid: 'p-1',
  created_at: '2026-12-22T09:00:00Z',
  workspace_role: 'agent',
  ...over,
})

afterEach(() => localStorage.clear())

describe('who is offered the setup flow', () => {
  it('a new staff member, once', () => {
    expect(shouldOfferSetupFlow(person(), 'acme', now)).toBe(true)
    markSetupFlowLeft('p-1', 'acme', now)
    expect(shouldOfferSetupFlow(person(), 'acme', now)).toBe(false)
  })

  it('per workspace: joining another workspace offers it there too', () => {
    markSetupFlowLeft('p-1', 'acme', now)
    expect(shouldOfferSetupFlow(person(), 'other', now)).toBe(true)
  })

  it('never someone who was already here, so an upgrade sends nobody through it', () => {
    expect(shouldOfferSetupFlow(person({ created_at: '2026-10-01T00:00:00Z' }), 'acme', now)).toBe(false)
  })

  it('never a requester', () => {
    expect(shouldOfferSetupFlow(person({ workspace_role: 'member' }), 'acme', now)).toBe(false)
  })

  it('not without a creation date to judge by', () => {
    expect(shouldOfferSetupFlow(person({ created_at: undefined }), 'acme', now)).toBe(false)
  })
})
