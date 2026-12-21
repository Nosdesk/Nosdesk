import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'

// The sole trader's journey on his phone. He owns the workspace and is its
// only tech; his mailbox forwards into an email channel, and each customer
// email opens a ticket nobody is assigned, in the default Backlog state,
// untriaged. For a month his default list showed his own finished work
// instead, and the Triage view looked at the wrong field.
//
// The tickets list mounts as in ticketsListFallThrough.spec.ts: the sync
// pool, the session and the saved views faked, the row renderers stubbed to
// list the ids they're given. The viewport is an iPhone's, so the list
// renders its card layout, which is what the iOS app shows. The backend half
// of the journey is backend/tests/it/sole_trader_journey.rs.

const ME = 'owner-uuid'
const MRS_JONES = 'customer-uuid'
/** An iPhone 15's CSS width. */
const PHONE_WIDTH = 393

const pool = vi.hoisted(() => ({ tickets: [] as unknown[] }))

vi.mock('@/sync/useWorkspaceGroup', async () => {
  const { ref } = await import('vue')
  return {
    useWorkspaceGroupSubscription: () => ({
      ready: ref(true),
      populated: ref(true),
      failed: ref(false),
      retry: () => {},
    }),
  }
})
vi.mock('@/sync/stores/tickets', async () => {
  const { computed, ref } = await import('vue')
  return {
    useSyncTicketsStore: () => ({
      all: () => ref(pool.tickets),
      byId: () => computed(() => null),
      patchPlan: async () => {},
      bulkMoveToWorkflowState: async () => {},
      bulkPatchKanbanFields: async () => {},
    }),
  }
})
vi.mock('@/stores/auth', () => ({
  useAuthStore: () => ({ user: { uuid: 'owner-uuid' }, isAdmin: true, isTechnician: true }),
}))
vi.mock('@/stores/savedViews', async () => {
  const { computed, ref } = await import('vue')
  return {
    useSavedViewsStore: () => ({
      viewsForProject: () => ref([]),
      loadStatus: () => computed(() => 'loaded'),
      ensureLoaded: async () => {},
      create: async () => null,
      update: async () => null,
      deleteView: async () => false,
    }),
  }
})
vi.mock('@/composables/useKnowledgeGaps', () => ({
  useFlagTicketMutation: () => ({ mutateAsync: async () => {} }),
}))

const stubs = vi.hoisted(() => ({
  stub: async (name: string) => {
    const { defineComponent, h } = await import('vue')
    return { default: defineComponent({ name, render: () => h('div') }) }
  },
  rows: async (name: string) => {
    const { defineComponent, h } = await import('vue')
    return {
      default: defineComponent({
        name,
        props: { cards: { type: Array, default: () => [] } },
        render() {
          const cards = this.cards as Array<{ id: number }>
          return h('ul', { 'data-rows': name }, cards.map((c) => h('li', String(c.id))))
        },
      }),
    }
  },
}))
vi.mock('@/components/views/TicketsHeader.vue', () => stubs.stub('TicketsHeader'))
vi.mock('@/components/views/TicketsTable.vue', () => stubs.rows('TicketsTable'))
vi.mock('@/components/views/TicketsCardList.vue', () => stubs.rows('TicketsCardList'))
vi.mock('@/components/common/PullToRefresh.vue', () => stubs.stub('PullToRefresh'))
vi.mock('@/components/views/TicketPreviewPane.vue', () => stubs.stub('TicketPreviewPane'))
vi.mock('@/components/views/SavedViewEditorModal.vue', () => stubs.stub('SavedViewEditorModal'))
vi.mock('@/components/views/SaveViewModal.vue', () => stubs.stub('SaveViewModal'))
vi.mock('@/components/views/TicketsBulkBar.vue', () => stubs.stub('TicketsBulkBar'))
vi.mock('@/components/views/FirstTicketsState.vue', () => stubs.stub('FirstTicketsState'))
vi.mock('@/components/common/ContextMenu.vue', () => stubs.stub('ContextMenu'))
vi.mock('@/components/UserSelectionModal.vue', () => stubs.stub('UserSelectionModal'))
vi.mock('@/components/ticketComponents/MergeTicketsDialog.vue', () => stubs.stub('MergeTicketsDialog'))
vi.mock('./calendar/CalendarView.vue', () => stubs.stub('CalendarView'))
vi.mock('./agenda/AgendaView.vue', () => stubs.stub('AgendaView'))
// The nav bar, for its Tickets badge: what it reads beyond the pool.
vi.mock('@/composables/useNotificationFeed', async () => {
  const { ref } = await import('vue')
  return { useNotificationFeed: () => ({ unreadCount: ref(0) }) }
})
vi.mock('@/plugins/loader', () => ({ getSlotRegistrations: () => [] }))
vi.mock('@/components/documentationComponents/DocumentationNav.vue', () => stubs.stub('DocumentationNav'))
vi.mock('@/components/RecentTickets.vue', () => stubs.stub('RecentTickets'))

import TicketsListView from './TicketsListView.vue'
import Navbar from '@/components/Navbar.vue'

/** A viewport `width` CSS pixels wide: min-width and max-width queries
 * answer against it, anything else doesn't match. */
function viewport(width: number): typeof window.matchMedia {
  return (query: string): MediaQueryList => {
    const min = /min-width:\s*(\d+)px/.exec(query)
    const max = /max-width:\s*(\d+)px/.exec(query)
    const matches =
      (min != null || max != null) &&
      (min == null || width >= Number(min[1])) &&
      (max == null || width <= Number(max[1]))
    return {
      matches,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    }
  }
}

let nextId = 1

function row(category: WorkflowStateCategory, assignee_uuid: string | null) {
  const id = nextId++
  const closed = category === 'done' || category === 'cancelled' || category === 'merged'
  return {
    id,
    number: id,
    title: `Job ${id}`,
    workflow_state: { id: 100 + id, name: category, category, color: 'gray' },
    priority: 'none',
    assignee_uuid,
    requester_uuid: null as string | null,
    triage_state: null as 'untriaged' | 'triaged' | null,
    due_date: null,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
    closed_at: closed ? '2026-11-02T00:00:00Z' : null,
  }
}

/** A ticket the inbound pipeline opened: it has marked every channel ticket
 * untriaged since before 1.1.12, and nothing cleared the mark until then. */
function fromMail(category: WorkflowStateCategory, assignee_uuid: string | null) {
  return { ...row(category, assignee_uuid), triage_state: 'untriaged' as 'untriaged' | 'triaged' }
}

/** What the 1.2 deploy's backfill (migration
 * 2026-11-29-000000_triage_state_backfill) leaves on an untriaged ticket:
 * triaged once it is assigned, off the default Backlog state or finished,
 * unless it sits in a triage state. */
function afterBackfill<T extends ReturnType<typeof fromMail>>(t: T): T {
  const c = t.workflow_state.category
  const finished = c === 'done' || c === 'cancelled' || c === 'merged'
  const handled = finished || (c !== 'triage' && (t.assignee_uuid != null || c !== 'backlog'))
  return t.triage_state === 'untriaged' && handled ? { ...t, triage_state: 'triaged' } : t
}

/** A finished job of his: done, cancelled or merged, and assigned to him.
 * His mail opened it, then the backfill marked it triaged. */
function finishedJob(category: 'done' | 'cancelled' | 'merged' = 'done') {
  return afterBackfill(fromMail(category, ME))
}

/** A job he is working on, opened by his mail and backfilled. */
function openJob() {
  return afterBackfill(fromMail('active', ME))
}

/** A customer's email as the inbound pipeline opens it: unassigned, in the
 * default Backlog state, untriaged. */
function mailTicket() {
  return {
    ...row('backlog', null),
    title: 'Leaking tap',
    requester_uuid: MRS_JONES,
    triage_state: 'untriaged' as const,
  }
}

const realMatchMedia = window.matchMedia
const realWidth = window.innerWidth
let wrapper: VueWrapper | null = null

beforeEach(() => {
  window.matchMedia = viewport(PHONE_WIDTH)
  window.innerWidth = PHONE_WIDTH
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
  pool.tickets = []
  window.matchMedia = realMatchMedia
  window.innerWidth = realWidth
})

/** Open the tickets list, at `view` or, with none, where the app lands. */
async function open(view?: string): Promise<VueWrapper> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/tickets', name: 'tickets', component: { render: () => null } }],
  })
  await router.push(view ? { path: '/tickets', query: { view } } : { path: '/tickets' })
  await router.isReady()
  wrapper = mountWithProviders(TicketsListView, {}, {}, [router])
  await flushPromises()
  return wrapper
}

/** Open the app's nav bar at the dashboard, as the phone shows it. */
async function openNav(): Promise<VueWrapper> {
  const page = { render: () => null }
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      ...['/', '/tickets', '/projects', '/assets', '/users', '/documentation', '/inbox'].map(
        (path) => ({ path, component: page }),
      ),
      { path: '/help-and-feedback', name: 'help', component: page },
    ],
  })
  await router.push('/')
  await router.isReady()
  const prefetch = { install: (app: import('vue').App) => void app.directive('prefetch', {}) }
  wrapper = mountWithProviders(Navbar, {}, {}, [router, prefetch])
  await flushPromises()
  return wrapper
}

/** The ticket ids the phone's card list shows; none when the list shows its
 * empty state instead. Never the desktop table. */
function cardsShown(w: VueWrapper): number[] {
  expect(w.find('[data-rows="TicketsTable"]').exists(), 'the desktop table is not shown').toBe(false)
  const list = w.find('[data-rows="TicketsCardList"]')
  if (!list.exists()) return []
  return list
    .findAll('li')
    .map((li) => Number(li.text()))
    .sort((a, b) => a - b)
}

const ids = (tickets: Array<{ id: number }>) => tickets.map((t) => t.id).sort((a, b) => a - b)

describe('the sole trader on his phone, with every job assigned to him finished', () => {
  it('sees the new mail where the app lands', async () => {
    const finished = [
      ...Array.from({ length: 30 }, () => finishedJob()),
      finishedJob('cancelled'),
      finishedJob('merged'),
    ]
    const mail = Array.from({ length: 4 }, () => mailTicket())
    pool.tickets = [...finished, ...mail]

    const w = await open()
    expect(cardsShown(w)).toEqual(ids(mail))
    // The list says why it is showing work that isn't his.
    expect(w.text()).toContain('ticket-list-empty-no-assigned-message')
    expect(w.text()).toContain('ticket-list-empty-showing-all-active')
  })
})

describe('the sole trader on his phone, with one open job of his own', () => {
  it('keeps to his job where the app lands', async () => {
    const mine = openJob()
    pool.tickets = [finishedJob(), mine, mailTicket(), mailTicket()]

    const w = await open()
    expect(cardsShown(w)).toEqual([mine.id])
    expect(w.text()).not.toContain('ticket-list-empty-no-assigned-message')
  })

  it('keeps an old mail nobody picked up in Triage after the backfill', async () => {
    const mine = openJob()
    const forgotten = afterBackfill(fromMail('backlog', null))
    const parked = afterBackfill(fromMail('in_review', null))
    pool.tickets = [finishedJob(), finishedJob('merged'), mine, forgotten, parked]

    const w = await open('triage')
    expect(cardsShown(w)).toEqual([forgotten.id])
  })

  // Mail opens in Backlog, untriaged, and the Triage view lists what waits
  // for triage, not only tickets in a triage state.
  it('reaches the new mail through the Triage view', async () => {
    const mine = openJob()
    const mail = [mailTicket(), mailTicket()]
    pool.tickets = [finishedJob(), mine, ...mail]

    const w = await open('triage')
    expect(cardsShown(w)).toEqual(ids(mail))
  })

  // The Tickets item on the phone's tab bar carries the count of tickets
  // waiting for triage, a link of its own to the Triage view.
  it('sees the Tickets nav badge count the two new mails and open Triage', async () => {
    pool.tickets = [finishedJob(), openJob(), mailTicket(), mailTicket()]
    // His older jobs came in by mail too, untriaged; only the backfill takes
    // them out of triage.
    expect(fromMail('active', ME).triage_state).toBe('untriaged')
    expect(openJob().triage_state).toBe('triaged')

    const w = await openNav()
    const badge = w.find('a[href="/tickets?view=triage"]')
    expect(badge.exists(), 'the badge links to the Triage view').toBe(true)
    expect(badge.text()).toBe('2')
  })
})
