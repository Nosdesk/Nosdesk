import { afterEach, describe, expect, it, vi } from 'vitest'
import type { VueWrapper } from '@vue/test-utils'
import type { Router } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import {
  headerState,
  listRouter,
  ME,
  resetTicketsList,
  settle,
  shownIds,
  ticket,
  ticketsList,
} from '@/test/ticketsListHarness'
import { ticketListLink } from '@/utils/ticketListLink'

// Links into the list, landing on a fresh or a cached (kept-alive) list.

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

let wrapper: VueWrapper | null = null
let router: Router

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
  resetTicketsList()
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

async function go(to: Parameters<Router['push']>[0]): Promise<void> {
  await router.push(to)
  await settle()
}

// slaBucket reads the live clock, so an on-track timer's target is ahead.
const sla = (breached: boolean) => ({
  start_at: '2026-11-01T00:00:00Z',
  target_at: breached ? '2026-11-02T00:00:00Z' : '2099-11-02T00:00:00Z',
  breached,
  paused: false,
  pill_color: breached ? 'red' : 'green',
})

function queue() {
  const breached = ticket('active', null, { sla: sla(true) })
  const onTrack = ticket('active', null, { sla: sla(false) })
  const mineBreached = ticket('active', ME, { sla: sla(true) })
  const closed = ticket('done', ME)
  ticketsList.tickets = [breached, onTrack, mineBreached, closed]
  return { breached, onTrack, mineBreached, closed }
}

describe('links into the ticket list', () => {
  it('opens the view a link names, with its chips as pills', async () => {
    const t = queue()
    const w = await mountAt({ view: 'all-active', sla: 'breached' })
    expect(headerState(w).view).toBe('all-active')
    expect(headerState(w).sla).toEqual(['breached'])
    expect(shownIds(w).sort()).toEqual([t.breached.id, t.mineBreached.id].sort())
  })

  it('reads a new link on a list that stayed mounted', async () => {
    const t = queue()
    const w = await mountAt({ view: 'all-active' })
    await go(ticketListLink({ view: 'all-active', chips: { sla: ['breached'] } }))
    expect(headerState(w).sla).toEqual(['breached'])
    expect(shownIds(w).sort()).toEqual([t.breached.id, t.mineBreached.id].sort())
  })

  it('clears the chips when a link names none', async () => {
    queue()
    const w = await mountAt({ view: 'all-active', sla: 'breached' })
    await go(ticketListLink({ view: 'all-active' }))
    expect(headerState(w).sla).toEqual([])
    expect(headerState(w).facets).toEqual([])
  })

  it('gives a bare /tickets the default view, chips cleared', async () => {
    queue()
    const w = await mountAt({ view: 'all-active', sla: 'breached' })
    await go('/tickets')
    expect(router.currentRoute.value.query).toEqual({ view: 'my-open' })
    expect(headerState(w).view).toBe('my-open')
    expect(headerState(w).facets).toEqual([])
  })

  it('opens an old chips-only link on All Active, not your own queue', async () => {
    const t = queue()
    const w = await mountAt({ sla: 'breached' })
    expect(router.currentRoute.value.query).toEqual({ view: 'all-active', sla: 'breached' })
    expect(shownIds(w).sort()).toEqual([t.breached.id, t.mineBreached.id].sort())
  })

  it('drops params and values it does not know', async () => {
    queue()
    await mountAt({ view: 'unassigned', status: 'open', segment_key: 'priority', sla: 'breached,bogus' })
    expect(router.currentRoute.value.query).toEqual({ view: 'unassigned', sla: 'breached' })
  })

  it('keeps a drill-down window and narrowing', async () => {
    queue()
    const query = {
      view: 'dashboard-resolved',
      from: '2026-11-01T00:00:00Z',
      to: '2026-11-08T00:00:00Z',
      outcome: 'done',
      credit: ME,
    }
    await mountAt(query)
    expect(router.currentRoute.value.query).toEqual(query)
  })

  it('writes a chip edit back into the URL', async () => {
    queue()
    const w = await mountAt({ view: 'all-active' })
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('toggle-filter', 'sla', 'paused')
    await settle()
    expect(router.currentRoute.value.query).toEqual({ view: 'all-active', sla: 'paused' })
  })

  it('keeps the latest search when its own URL write lands as the next keystroke arrives', async () => {
    queue()
    const w = await mountAt({ view: 'all-active' })
    const header = w.findComponent({ name: 'TicketsHeader' })
    // The next keystroke arrives in the same tick the first write lands.
    const stop = router.afterEach((to) => {
      if (to.query.q === 'p') header.vm.$emit('set-filter-text', 'title', 'pr')
    })
    header.vm.$emit('set-filter-text', 'title', 'p')
    await settle()
    stop()
    expect(headerState(w).title).toBe('pr')
    expect(router.currentRoute.value.query).toEqual({ view: 'all-active', q: 'pr' })
  })

  it('does not cancel a navigation in flight with its own URL write', async () => {
    queue()
    const w = await mountAt({ view: 'all-active' })
    const held: Array<() => void> = []
    router.beforeEach((to) => (to.name === 'ticket-view' ? new Promise<void>((r) => held.push(r)) : undefined))
    const opening = router.push('/tickets/1')
    await settle()
    // A chip changes while the ticket is still opening.
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('toggle-filter', 'sla', 'paused')
    await settle()
    held.forEach((release) => release())
    await opening
    await settle()
    expect(router.currentRoute.value.fullPath).toBe('/tickets/1')
  })

  it('writes no chips into another page while it is off screen', async () => {
    queue()
    const w = await mountAt({ view: 'all-active' })
    await go({ path: '/tickets/1', query: { tab: 'notes' } })
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('toggle-filter', 'sla', 'paused')
    await settle()
    expect(router.currentRoute.value.fullPath).toBe('/tickets/1?tab=notes')
  })

  it('leaves another page alone while the list is cached', async () => {
    queue()
    const w = await mountAt({ view: 'all-active', sla: 'breached' })
    await go({ path: '/tickets/1', query: { tab: 'notes' } })
    expect(router.currentRoute.value.fullPath).toBe('/tickets/1?tab=notes')
    expect(headerState(w).sla).toEqual(['breached'])
  })

  it('starts a switched-to view without the last view\'s chips', async () => {
    queue()
    const w = await mountAt({ view: 'all-active', sla: 'breached' })
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('select-view', 'all-tickets')
    await settle()
    expect(router.currentRoute.value.query).toEqual({ view: 'all-tickets' })
    expect(headerState(w).facets).toEqual([])
  })

  it("narrows an old profile link's `current` to you", async () => {
    const yours = ticket('active', ME)
    ticketsList.tickets = [yours, ticket('active', 'other')]
    const w = await mountAt({ assignee: 'current' })
    expect(router.currentRoute.value.query).toEqual({ view: 'all-active', assignee: ME })
    expect(shownIds(w)).toEqual([yours.id])
  })

  it('narrows to a requester from a profile link', async () => {
    const theirs = ticket('active', null, { requester_uuid: 'them' })
    ticketsList.tickets = [theirs, ticket('active', null, { requester_uuid: 'other' })]
    const w = await mountAt({ view: 'all-active', requester: 'them' })
    expect(headerState(w).facets).toEqual(['requester'])
    expect(shownIds(w)).toEqual([theirs.id])
  })
})
