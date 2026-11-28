import { afterEach, describe, expect, it, vi } from 'vitest'
import type { VueWrapper } from '@vue/test-utils'
import type { Router } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import {
  listRouter,
  resetTicketsList,
  settle,
  shownIds,
  ticket,
  ticketsList,
} from '@/test/ticketsListHarness'

// Which rows the list shows and acts on.

vi.mock('@/sync/useWorkspaceGroup', () => import('@/test/ticketsListHarness').then((h) => h.workspaceGroupModule()))
vi.mock('@/sync/stores/tickets', () => import('@/test/ticketsListHarness').then((h) => h.ticketsStoreModule()))
vi.mock('@/stores/auth', () => import('@/test/ticketsListHarness').then((h) => h.authStoreModule()))
vi.mock('@/stores/savedViews', () => import('@/test/ticketsListHarness').then((h) => h.savedViewsStoreModule()))
vi.mock('@/composables/useKnowledgeGaps', () => import('@/test/ticketsListHarness').then((h) => h.knowledgeGapsModule()))
vi.mock('@/components/views/TicketsHeader.vue', () => import('@/test/ticketsListHarness').then((h) => h.headerModule()))
vi.mock('@/components/views/TicketsTable.vue', () => import('@/test/ticketsListHarness').then((h) => h.rowsModule('TicketsTable')))
vi.mock('@/components/views/TicketsCardList.vue', () => import('@/test/ticketsListHarness').then((h) => h.rowsModule('TicketsCardList')))
vi.mock('./calendar/CalendarView.vue', () => import('@/test/ticketsListHarness').then((h) => h.rowsModule('CalendarView')))
vi.mock('@/components/common/PullToRefresh.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('PullToRefresh')))
vi.mock('@/components/views/TicketPreviewPane.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('TicketPreviewPane')))
vi.mock('@/components/views/SavedViewEditorModal.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('SavedViewEditorModal')))
vi.mock('@/components/views/SaveViewModal.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('SaveViewModal')))
vi.mock('@/components/views/TicketsBulkBar.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('TicketsBulkBar')))
vi.mock('@/components/views/FirstTicketsState.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('FirstTicketsState')))
vi.mock('@/components/common/ContextMenu.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('ContextMenu')))
vi.mock('@/components/UserSelectionModal.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('UserSelectionModal')))
vi.mock('@/components/ticketComponents/MergeTicketsDialog.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('MergeTicketsDialog')))
vi.mock('./agenda/AgendaView.vue', () => import('@/test/ticketsListHarness').then((h) => h.stubModule('AgendaView')))

import TicketsListView from './TicketsListView.vue'
import { ALL_ACTIVE_VIEW, ALL_TICKETS_VIEW, AWAITING_APPROVAL_VIEW } from '@nosdesk/core/sync/views/builtinViews'
import { applyWorkspaceCapabilities, resetWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'

let wrapper: VueWrapper | null = null
let router: Router

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
  resetTicketsList()
  resetWorkspaceCapabilities()
  localStorage.clear()
})

async function mountAt(query: Record<string, string>): Promise<VueWrapper> {
  router = listRouter()
  await router.push({ path: '/tickets', query })
  await router.isReady()
  wrapper = mountWithProviders(TicketsListView, {}, {}, [router])
  await settle()
  return wrapper
}

const selectedIds = (w: VueWrapper) =>
  [...((w.findComponent({ name: 'TicketsBulkBar' }).vm.$attrs['selected-ids'] as string[]) ?? [])].sort()

describe('bulk selection with a group collapsed', () => {
  async function grouped() {
    const high = [ticket('active', null, { priority: 'high' }), ticket('active', null, { priority: 'high' })]
    const low = ticket('active', null, { priority: 'low' })
    ticketsList.tickets = [...high, low]
    const w = await mountAt({ view: 'all-active' })
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('set-group-by', 'priority')
    await settle()
    return { w, high, low }
  }

  it('selects only the rows on screen', async () => {
    const { w, low } = await grouped()
    w.findComponent({ name: 'TicketsCardList' }).vm.$emit('toggle-bucket', 'priority:high')
    await settle()
    w.findComponent({ name: 'TicketsBulkBar' }).vm.$emit('select-all')
    await settle()
    expect(selectedIds(w)).toEqual([String(low.id)])
  })

  it('lets go of rows whose group collapses', async () => {
    const { w, low } = await grouped()
    w.findComponent({ name: 'TicketsBulkBar' }).vm.$emit('select-all')
    await settle()
    expect(selectedIds(w)).toHaveLength(3)
    w.findComponent({ name: 'TicketsCardList' }).vm.$emit('toggle-bucket', 'priority:high')
    await settle()
    expect(selectedIds(w)).toEqual([String(low.id)])
  })
})

describe('merged tickets', () => {
  it('stay out of All Tickets and the calendar', async () => {
    const done = ticket('done', null)
    const open = ticket('active', null, { due_date: '2026-11-20' })
    const merged = ticket('merged', null, { due_date: '2026-11-20' })
    ticketsList.tickets = [done, open, merged]
    let w = await mountAt({ view: 'all-tickets' })
    expect(shownIds(w).sort()).toEqual([done.id, open.id].sort())
    wrapper?.unmount()
    w = await mountAt({ view: 'calendar' })
    expect(shownIds(w)).not.toContain(merged.id)
  })

  it('still count in a drill-down whose KPI counts them', async () => {
    const merged = ticket('merged', null)
    ticketsList.tickets = [ticket('active', null), merged]
    const w = await mountAt({ view: 'dashboard-created' })
    expect(shownIds(w)).toContain(merged.id)
  })
})

describe('a workspace that holds requests for approval', () => {
  function holding() {
    applyWorkspaceCapabilities({ approvals_enabled: true, approvals_held: true })
  }

  it('keeps a held request out of the working queues, and in All Tickets and the Open drill-down', async () => {
    holding()
    const open = ticket('active', null)
    const held = ticket('triage', null, { approval_state: 'pending' })
    ticketsList.tickets = [open, held]
    let w = await mountAt({ view: 'all-active' })
    expect(shownIds(w)).toEqual([open.id])
    wrapper?.unmount()
    w = await mountAt({ view: 'all-tickets' })
    expect(shownIds(w).sort()).toEqual([open.id, held.id].sort())
    wrapper?.unmount()
    w = await mountAt({ view: 'dashboard-open' })
    expect(shownIds(w).sort()).toEqual([open.id, held.id].sort())
  })

  it('holds requests in a saved copy of a built-in as the built-in does', async () => {
    holding()
    const open = ticket('active', null)
    const held = ticket('triage', null, { approval_state: 'pending' })
    ticketsList.tickets = [open, held]
    const copy = (uuid: string, base: typeof ALL_ACTIVE_VIEW) => ({
      uuid, name: uuid, scope: 'private', scope_id: 'owner-uuid', shape: base.shape,
      filter: { ...base.filter, base_view: base.id },
    })
    ticketsList.saved = [
      copy('my-approvals', AWAITING_APPROVAL_VIEW),
      copy('my-active', ALL_ACTIVE_VIEW),
      copy('everything', ALL_TICKETS_VIEW),
    ]
    let w = await mountAt({ view: 'my-approvals' })
    expect(shownIds(w)).toEqual([held.id])
    wrapper?.unmount()
    w = await mountAt({ view: 'my-active' })
    expect(shownIds(w)).toEqual([open.id])
    wrapper?.unmount()
    w = await mountAt({ view: 'everything' })
    expect(shownIds(w).sort()).toEqual([open.id, held.id].sort())
  })

  it('does not take a workspace whose only tickets are held for its first run', async () => {
    holding()
    ticketsList.tickets = [ticket('triage', null, { approval_state: 'pending' })]
    const w = await mountAt({ view: 'all-active' })
    expect(w.findComponent({ name: 'FirstTicketsState' }).exists()).toBe(false)
    expect(w.text()).toContain('ticket-list-empty-no-active-title')
  })
})

describe('isHeldForApproval', () => {
  it('holds a pending request only where the workspace holds them back', async () => {
    const { isHeldForApproval } = await import('@nosdesk/core/sync/views/heldForApproval')
    expect(isHeldForApproval({ approval_state: 'pending' }, { approvalsHeld: true })).toBe(true)
    expect(isHeldForApproval({ approval_state: 'pending' }, { approvalsHeld: false })).toBe(false)
    expect(isHeldForApproval({ approval_state: 'approved' }, { approvalsHeld: true })).toBe(false)
  })
})
