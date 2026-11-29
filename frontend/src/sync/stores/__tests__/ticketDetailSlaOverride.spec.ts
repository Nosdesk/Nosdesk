/**
 * Turning a ticket's SLA on. A ticket that predates SLA coming back on is
 * untimed while its `sla_override` already says `auto`, so the write goes out
 * anyway and the server times it from then. Anything else that wouldn't
 * change the override sends nothing.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'

const row = ref<Record<string, unknown> | null>(null)
vi.mock('vue-router', () => ({ useRouter: () => ({ push: vi.fn() }) }))
vi.mock('@nosdesk/core/sync/composables', () => ({
  useEntity: () => row,
  useReference: () => ref(null),
  useAggregate: () => ref([]),
}))
vi.mock('@nosdesk/core/sync/pool', () => ({ upsert: vi.fn(), remove: vi.fn(), get: vi.fn() }))
const dispatchOptimistic = vi.fn()
vi.mock('@/sync/queue', () => ({
  dispatchOptimistic: (...args: unknown[]) => dispatchOptimistic(...args),
}))
vi.mock('@nosdesk/core/stores/workflowStates', () => ({ useWorkflowStatesStore: () => ({}) }))
vi.mock('@/stores/recentTickets', () => ({
  useRecentTicketsStore: () => ({ recordTicketView: vi.fn(), updateTicketData: vi.fn() }),
}))
vi.mock('@nosdesk/core/services/ticketService', () => ({
  default: {},
  getCommentsByTicketId: vi.fn(),
}))
vi.mock('@nosdesk/core/services/projectService', () => ({ projectService: {} }))
vi.mock('@nosdesk/core/stores/toast', () => ({
  useToastStore: () => ({ error: vi.fn(), warning: vi.fn(), removeToast: vi.fn() }),
}))
vi.mock('@/i18n', () => ({ translate: (key: string) => key }))

import { useTicketDetail } from '../ticketDetail'

beforeEach(() => setActivePinia(createPinia()))
afterEach(() => {
  vi.clearAllMocks()
  row.value = null
})

describe('turning SLA on for a ticket', () => {
  it('writes auto for an untimed ticket that already says auto', async () => {
    row.value = { id: 7, sla_override: 'auto', sla_untimed: true }
    await useTicketDetail(7).updateSlaOverride('auto')
    expect(dispatchOptimistic).toHaveBeenCalledWith('ticket', 7, {
      forward: { sla_override: 'auto' },
      inverse: { sla_override: 'auto' },
    })
  })

  it('sends nothing for a timed ticket set to what it already is', async () => {
    row.value = { id: 7, sla_override: 'auto', sla_untimed: false }
    await useTicketDetail(7).updateSlaOverride('auto')
    expect(dispatchOptimistic).not.toHaveBeenCalled()
  })

  it('removes SLA from a timed ticket', async () => {
    row.value = { id: 7, sla_override: 'auto', sla_untimed: false }
    await useTicketDetail(7).updateSlaOverride('none')
    expect(dispatchOptimistic).toHaveBeenCalledWith('ticket', 7, {
      forward: { sla_override: 'none' },
      inverse: { sla_override: 'auto' },
    })
  })
})
