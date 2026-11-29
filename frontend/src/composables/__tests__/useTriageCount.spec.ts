import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { SyncTicket } from '@/sync/stores/tickets'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'

// The pool, who is signed in, and whether the workspace holds approvals back.
const fixture = vi.hoisted(() => ({
  tickets: null as unknown as import('vue').Ref<Partial<SyncTicket>[]>,
  auth: { isTechnician: true },
  held: null as unknown as import('vue').Ref<boolean>,
}))
vi.mock('@/sync/stores/tickets', () => ({
  useSyncTicketsStore: () => ({ all: () => fixture.tickets }),
}))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => fixture.auth }))
vi.mock('@/composables/useWorkspaceCapabilities', () => ({
  useWorkspaceCapabilities: () => ({ approvalsHeld: fixture.held }),
}))

import { TRIAGE_VIEW_PATH, useTriageCount } from '../useTriageCount'

function ticket(
  category: WorkflowStateCategory,
  triage_state: SyncTicket['triage_state'],
  approval_state: SyncTicket['approval_state'] = null,
): Partial<SyncTicket> {
  return {
    workflow_state: { id: 1, name: category, category, color: 'gray' },
    triage_state,
    approval_state,
  }
}

beforeEach(() => {
  fixture.tickets = ref([])
  fixture.auth.isTechnician = true
  fixture.held = ref(false)
})

describe('the Triage nav count', () => {
  it('counts what waits for triage in the pool, live', () => {
    fixture.tickets.value = [
      ticket('backlog', 'untriaged'),
      ticket('backlog', 'untriaged'),
      ticket('triage', null),
      ticket('backlog', 'triaged'),
      ticket('done', 'untriaged'),
      ticket('active', null),
    ]
    const count = useTriageCount()
    expect(count.value).toBe(3)
    fixture.tickets.value = [...fixture.tickets.value, ticket('active', 'untriaged')]
    expect(count.value).toBe(4)
    fixture.tickets.value = fixture.tickets.value.slice(1)
    expect(count.value).toBe(3)
  })

  it('leaves out a request held back for approval', () => {
    fixture.tickets.value = [ticket('backlog', 'untriaged', 'pending'), ticket('backlog', 'untriaged')]
    const count = useTriageCount()
    expect(count.value).toBe(2)
    fixture.held.value = true
    expect(count.value).toBe(1)
  })

  it('is zero for someone who does not handle tickets', () => {
    fixture.auth.isTechnician = false
    fixture.tickets.value = [ticket('backlog', 'untriaged')]
    expect(useTriageCount().value).toBe(0)
  })

  it('leads to the Triage view', () => {
    expect(TRIAGE_VIEW_PATH).toEqual({ path: '/tickets', query: { view: 'triage' } })
  })
})
