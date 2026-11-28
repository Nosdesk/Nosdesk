import { afterEach, describe, expect, it } from 'vitest'
import type { VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import TicketsHeader from '@/components/views/TicketsHeader.vue'
import { FACET_ORDER, getOptionsFor } from '@/components/views/filterFacets'
import type { CardData } from '@nosdesk/core/sync/views/types'

function card(id: number, requester_uuid: string | null): CardData {
  return {
    id,
    number: id,
    title: `Ticket ${id}`,
    workflow_state: { id: 1, name: 'Open', category: 'active', color: 'gray' },
    priority: 'none',
    requester_uuid,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
  }
}

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
})

describe('the requester chip', () => {
  it('offers each requester in the view once, by name', () => {
    const resolve = (uuid: string) =>
      uuid === 'r1' ? { uuid, name: 'Dana Whitlock', email: 'dana@example.com' } : null
    const options = getOptionsFor('requester', [card(1, 'r1'), card(2, 'r1'), card(3, null)], resolve as never)
    expect(options).toEqual([{ value: 'r1', label: 'Dana Whitlock', hint: 'dana@example.com' }])
    expect(FACET_ORDER).toContain('requester')
  })

  it('shows as a pill in the header with the requester named', () => {
    pool.upsert('user', 'r1', { uuid: 'r1', name: 'Dana Whitlock', email: 'dana@example.com' })
    wrapper = mountWithProviders(TicketsHeader, {
      tabItems: [],
      overflowItems: [],
      allViewItems: [],
      activeViewId: 'all-active',
      sourceCards: [card(1, 'r1')],
      density: 'comfortable',
      groupBy: 'none',
      sortField: 'last_activity_at',
      sortDir: 'desc',
      visibleColumns: [],
      canSaveLayoutToView: false,
      layoutDirty: false,
      summarySegments: [],
      activeFacets: ['requester'],
      filterTitle: '',
      filterStatus: new Set(),
      filterPriority: new Set(),
      filterAssignee: new Set(),
      filterRequester: new Set(['r1']),
      filterSla: new Set(),
      filterCycle: new Set(),
      splitViewEnabled: false,
      facetOrder: FACET_ORDER,
      availableColumns: [],
    })
    expect(wrapper.text()).toContain('filter-facet-requester')
    expect(wrapper.text()).toContain('Dana Whitlock')
  })
})
