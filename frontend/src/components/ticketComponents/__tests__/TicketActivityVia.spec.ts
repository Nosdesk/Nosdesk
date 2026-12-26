import { afterEach, expect, it, vi } from 'vitest'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'

const KYLE = 'k-1'
const api = vi.hoisted(() => ({ events: [] as unknown[] }))
vi.mock('@nosdesk/core/services/ticketService', () => ({
  getTicketActivity: async () => ({ events: api.events, next_cursor: null }),
}))
vi.mock('@/composables/useTicketActivitySSE', () => ({ useTicketActivitySSE: () => {} }))
vi.mock('@/utils/ticketNumbers', () => ({ ticketNumber: () => 1, ticketRoute: () => '/' }))
vi.mock('@/composables/useTicketNumberLookup', () => ({ numberForTicketId: () => 1 }))

import TicketActivity from '../TicketActivity.vue'

const change = (sync_id: number, via: 'mcp' | null) => ({
  sync_id,
  aggregate: 'ticket',
  aggregate_id: '1',
  op: 'U',
  event_type: 'ticket.priority_changed',
  data: { priority: 'high' },
  actor_uuid: KYLE,
  actor_kind: 'user',
  actor_ref: via && 'mcp:0190',
  via,
  occurred_at: '2026-12-21T10:00:00Z',
})

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  pool.remove('user', KYLE)
})

it("marks an agent's changes and never folds them in with the person's own", async () => {
  pool.upsert('user', KYLE, { uuid: KYLE, name: 'Kyle' })
  api.events = [change(4, 'mcp'), change(3, 'mcp'), change(2, null), change(1, null)]
  const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: { template: '<i />' } }] })
  wrapper = mountWithProviders(TicketActivity, { ticketId: 1 }, {}, [router])
  await flushPromises()

  const bundles = wrapper.findAll('button[aria-controls*="bundle"]')
  expect(bundles).toHaveLength(2)
  expect(bundles[0].text()).toContain('Kyle actor-via-mcp ')
  expect(bundles[1].text()).not.toContain('actor-via-mcp')
})
