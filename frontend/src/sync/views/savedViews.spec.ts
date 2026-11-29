import { afterEach, describe, expect, it, vi } from 'vitest'
import type { VueWrapper } from '@vue/test-utils'
import type { Router } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import { ticketListLink } from '@/utils/ticketListLink'
import {
  headerState,
  keptAliveRouter,
  KeptAliveShell,
  listRouter,
  ME,
  resetTicketsList,
  settle,
  shownIds,
  ticket,
  ticketsList,
} from '@/test/ticketsListHarness'
import { savedViewBase } from '@nosdesk/core/sync/views/savedViewBase'
import { ALL_ACTIVE_VIEW, MY_DAY_VIEW, MY_OPEN_VIEW } from '@nosdesk/core/sync/views/builtinViews'

// Saved views: what "Save as view" stores and how a saved view opens.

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

const scope = { project_ids: 'all', cycle_ids: 'all', group_ids: 'all', include_archived: false }
const listShape = { ...MY_OPEN_VIEW.shape }

function savedView(uuid: string, filter: Record<string, unknown>, shape: Record<string, unknown> = listShape) {
  return { uuid, name: uuid, scope: 'private', scope_id: ME, shape, filter }
}

async function saveAs(w: VueWrapper, name: string): Promise<Record<string, unknown>> {
  w.findComponent({ name: 'TicketsHeader' }).vm.$emit('save-as-view')
  w.findComponent({ name: 'SaveViewModal' }).vm.$emit('save', name)
  await settle()
  return ticketsList.created.at(-1) as Record<string, unknown>
}

describe('Save as view', () => {
  it('stores the chips and a reference to the built-in', async () => {
    ticketsList.tickets = [ticket('active', null)]
    const w = await mountAt({ view: 'all-active', sla: 'breached', q: 'printer' })
    const body = await saveAs(w, 'Breaching')
    const filter = body.filter as Record<string, unknown>
    expect(filter.base_view).toBe('all-active')
    expect(filter.chips).toEqual({ text: 'printer', sla: ['breached'] })
    // Clients that predate the reference still read a working copy.
    expect(filter.predicate).toEqual(ALL_ACTIVE_VIEW.filter.predicate)
    expect(router.currentRoute.value.query).toEqual({ view: 'created-uuid', q: 'printer', sla: 'breached' })
  })

  it('is not offered, and refuses, for a view the list cannot show', async () => {
    ticketsList.tickets = [ticket('active', null)]
    const w = await mountAt({ view: 'no-such-view' })
    expect(headerState(w).canSaveView).toBe(false)
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('save-as-view')
    w.findComponent({ name: 'SaveViewModal' }).vm.$emit('save', 'Nothing')
    await settle()
    expect(ticketsList.created).toEqual([])
  })

  it('keeps the reference when saving a copy of a saved copy', async () => {
    ticketsList.saved = [savedView('copy', { ...MY_OPEN_VIEW.filter, base_view: 'my-open' })]
    const w = await mountAt({ view: 'copy' })
    const body = await saveAs(w, 'Copy of copy')
    expect((body.filter as Record<string, unknown>).base_view).toBe('my-open')
  })
})

describe('a saved view', () => {
  it('made from a built-in shows the built-in as it is now', async () => {
    const open = ticket('active', ME)
    ticketsList.tickets = [open, ticket('done', ME), ticket('merged', ME)]
    // A copy of My Open saved before My Open left out closed work.
    ticketsList.saved = [savedView('old-mine', { predicate: { combinator: 'AND', children: [] }, quick_filters: ['mine'], scope })]
    const w = await mountAt({ view: 'old-mine' })
    expect(shownIds(w)).toEqual([open.id])
  })

  it('opens with its chips as pills, which stay cleared once cleared', async () => {
    const high = ticket('active', null, { priority: 'high' })
    ticketsList.tickets = [high, ticket('active', null)]
    ticketsList.saved = [savedView('urgent', { ...ALL_ACTIVE_VIEW.filter, base_view: 'all-active', chips: { priority: ['high'] } })]
    const w = await mountAt({ view: 'urgent' })
    expect(headerState(w).priority).toEqual(['high'])
    expect(shownIds(w)).toEqual([high.id])
    expect(router.currentRoute.value.query).toEqual({ view: 'urgent', priority: 'high' })
    w.findComponent({ name: 'TicketsHeader' }).vm.$emit('clear-filter', 'priority')
    await settle()
    expect(headerState(w).priority).toEqual([])
    expect(router.currentRoute.value.query).toEqual({ view: 'urgent' })
  })
})

describe('a saved view reopened on the kept-alive list', () => {
  it('sets its chips again each time a link opens it', async () => {
    const high = ticket('active', null, { priority: 'high' })
    ticketsList.tickets = [high, ticket('active', null)]
    ticketsList.saved = [savedView('urgent', { ...ALL_ACTIVE_VIEW.filter, base_view: 'all-active', chips: { priority: ['high'] } })]
    router = keptAliveRouter(TicketsListView)
    await router.push(ticketListLink({ view: 'urgent' }))
    await router.isReady()
    wrapper = mountWithProviders(KeptAliveShell, {}, {}, [router])
    await settle()
    const list = () => wrapper!.findComponent({ name: 'TicketsListView' })
    expect(headerState(wrapper).priority).toEqual(['high'])
    list().findComponent({ name: 'TicketsHeader' }).vm.$emit('clear-filter', 'priority')
    await settle()
    expect(headerState(wrapper).priority).toEqual([])
    // Open a ticket, then follow a link back to the view.
    await router.push('/tickets/1')
    await settle()
    expect(wrapper.text()).toContain('ticket page')
    await router.push(ticketListLink({ view: 'urgent' }))
    await settle()
    expect(headerState(wrapper).priority).toEqual(['high'])
    expect(router.currentRoute.value.query).toEqual({ view: 'urgent', priority: 'high' })
  })
})

describe('a view the list cannot show', () => {
  const noticeText = (w: VueWrapper) => w.find('[data-list-notice]').exists() ? w.find('[data-list-notice]').text() : null

  it('says a deleted or unknown view is not available, and shows no other view', async () => {
    ticketsList.tickets = [ticket('active', ME), ticket('active', null)]
    const w = await mountAt({ view: '11111111-2222-3333-4444-555555555555' })
    expect(noticeText(w)).toContain('ticket-list-view-not-found-title')
    expect(shownIds(w)).toEqual([])
    expect(router.currentRoute.value.query).toEqual({ view: '11111111-2222-3333-4444-555555555555' })
  })

  it('says it is loading while saved views load', async () => {
    ticketsList.tickets = [ticket('active', ME)]
    ticketsList.savedStatus = 'loading'
    const w = await mountAt({ view: 'not-yet' })
    expect(noticeText(w)).toContain('ticket-list-view-loading')
    expect(shownIds(w)).toEqual([])
  })

  it('offers to try again when saved views failed to load', async () => {
    ticketsList.tickets = [ticket('active', ME)]
    ticketsList.savedStatus = 'failed'
    const w = await mountAt({ view: 'some-view' })
    expect(noticeText(w)).toContain('ticket-list-view-load-failed-title')
    expect(noticeText(w)).toContain('ticket-list-retry')
  })

  it('says a saved filter it cannot apply is unsupported, and shows no tickets', async () => {
    ticketsList.tickets = [ticket('active', ME)]
    ticketsList.saved = [savedView('tagged', {
      predicate: { combinator: 'AND', children: [{ field: 'tag_ids', op: 'has', value: 3 }] },
      quick_filters: [],
      scope,
    })]
    const w = await mountAt({ view: 'tagged' })
    expect(noticeText(w)).toContain('ticket-list-view-unsupported-title')
    expect(shownIds(w)).toEqual([])
  })

  it('treats a board-shaped saved view as not available, and leaves it out of the menu', async () => {
    ticketsList.tickets = [ticket('active', ME)]
    ticketsList.saved = [savedView('board', { ...ALL_ACTIVE_VIEW.filter }, { type: 'kanban' })]
    const w = await mountAt({ view: 'board' })
    expect(noticeText(w)).toContain('ticket-list-view-not-found-title')
    expect(headerState(w).menu).not.toContain('board')
  })
})

describe('a list whose tickets did not load', () => {
  it('says so and offers to try again, not "All caught up"', async () => {
    ticketsList.populated = false
    ticketsList.failed = true
    const w = await mountAt({ view: 'my-open' })
    expect(w.find('[data-list-notice]').text()).toContain('ticket-list-load-failed-title')
    expect(w.text()).not.toContain('ticket-list-empty-all-caught-up-title')
  })

  it('shows loading, not a failure or "All caught up", while the pool has not caught up', async () => {
    // The subscribe returned at once: another view's bootstrap is still
    // streaming, or the fetch waits for the runtime.
    ticketsList.populated = false
    ticketsList.failed = false
    const w = await mountAt({ view: 'my-open' })
    expect(w.text()).toContain('ticket-list-loading')
    expect(w.find('[data-list-notice]').exists()).toBe(false)
    expect(w.text()).not.toContain('ticket-list-empty-all-caught-up-title')
  })

  it('shows the rows it has, and says it could not finish loading', async () => {
    const mine = ticket('active', ME)
    ticketsList.tickets = [mine]
    ticketsList.failed = true
    const w = await mountAt({ view: 'my-open' })
    expect(w.find('[data-list-notice]').exists()).toBe(false)
    expect(shownIds(w)).toEqual([mine.id])
    const partial = w.find('[data-load-partial]')
    expect(partial.text()).toContain('ticket-list-load-partial')
    expect(partial.text()).toContain('ticket-list-retry')
  })

  it('says the load failed, not that the view is empty, when none of a partial load is in the view', async () => {
    ticketsList.tickets = [ticket('active', ME)]
    ticketsList.failed = true
    const w = await mountAt({ view: 'unassigned' })
    expect(w.find('[data-list-notice]').text()).toContain('ticket-list-load-failed-title')
    expect(w.text()).not.toContain('ticket-list-empty-unassigned-title')
    expect(w.text()).not.toContain('ticket-list-empty-all-caught-up-title')
    expect(w.find('[data-load-partial]').exists()).toBe(false)
  })
})

describe('savedViewBase', () => {
  const shape = { type: 'list' as const }
  it('reads the stored reference', () => {
    expect(savedViewBase({ base_view: 'unassigned' }, shape)?.id).toBe('unassigned')
    expect(savedViewBase({ base_view: 'dashboard-open' }, shape)).toBeNull()
  })

  it('recognises copies of the built-ins, old and current', () => {
    const old = (children: unknown[], quick: string[]) =>
      ({ predicate: { combinator: 'AND', children }, quick_filters: quick, scope }) as never
    const oldActive = [{ field: 'workflow_state.category', op: 'not_in', value: ['cancelled', 'done'] }]
    expect(savedViewBase(old([], ['mine']), shape)?.id).toBe('my-open')
    expect(savedViewBase(old(oldActive, []), shape)?.id).toBe('all-active')
    expect(savedViewBase(old(oldActive, ['unassigned']), shape)?.id).toBe('unassigned')
    expect(savedViewBase(old([], []), shape)?.id).toBe('all-tickets')
    expect(savedViewBase(old([], []), { type: 'calendar' })?.id).toBe('calendar')
    // My day and My Open share a filter; either way the copy shows it.
    expect(savedViewBase(MY_OPEN_VIEW.filter, MY_DAY_VIEW.shape)?.filter).toEqual(MY_DAY_VIEW.filter)
  })

  it('leaves a filter of its own alone', () => {
    const own = { predicate: { combinator: 'AND', children: [{ field: 'priority', op: 'eq', value: 'high' }] }, quick_filters: [], scope }
    expect(savedViewBase(own as never, shape)).toBeNull()
    expect(savedViewBase({ ...ALL_ACTIVE_VIEW.filter, text_query: 'vpn' }, shape)).toBeNull()
  })
})
