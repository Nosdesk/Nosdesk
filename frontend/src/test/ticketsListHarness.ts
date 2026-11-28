/**
 * Mount harness for the tickets list (`TicketsListView`), shared by its
 * specs. The sync pool, the session and the saved views are faked through
 * the `ticketsList` state below, and the renderers are stubbed: a row list
 * renders the ids it is handed, the header renders the props it is given.
 * What runs for real is the list's own wiring.
 *
 * A spec mocks the modules through the factories, which it imports lazily
 * so `vi.mock`'s hoisting can reach them:
 *
 *   vi.mock('@/sync/useWorkspaceGroup', () => import('@/test/ticketsListHarness').then((h) => h.workspaceGroupModule()))
 */
import { computed, defineComponent, h, KeepAlive, ref, type Component } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter, RouterView, type Router } from 'vue-router'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'

export const ME = 'owner-uuid'

export const ticketsList = {
  tickets: [] as Array<Record<string, unknown> & { id: number }>,
  saved: [] as unknown[],
  savedStatus: 'loaded' as 'loading' | 'loaded' | 'failed',
  populated: true,
  failed: false,
  created: [] as unknown[],
  users: new Map<string, { uuid: string; name: string; email: string }>(),
}

export function resetTicketsList(): void {
  ticketsList.tickets = []
  ticketsList.saved = []
  ticketsList.savedStatus = 'loaded'
  ticketsList.populated = true
  ticketsList.failed = false
  ticketsList.created = []
  ticketsList.users = new Map()
  nextId = 1
}

let nextId = 1
const CATEGORIES: WorkflowStateCategory[] = [
  'triage', 'backlog', 'active', 'in_review', 'done', 'cancelled', 'merged',
]

/** A pooled ticket. Each category has its own workflow state id (100 + index). */
export function ticket(
  category: WorkflowStateCategory,
  assignee_uuid: string | null,
  extra: Record<string, unknown> = {},
): Record<string, unknown> & { id: number } {
  const id = nextId++
  const closed = category === 'done' || category === 'cancelled' || category === 'merged'
  return {
    id,
    number: id,
    title: `Ticket ${id}`,
    workflow_state: { id: 100 + CATEGORIES.indexOf(category), name: category, category, color: 'gray' },
    priority: 'none',
    assignee_uuid,
    requester_uuid: null,
    due_date: null,
    triage_state: null,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
    closed_at: closed ? '2026-11-02T00:00:00Z' : null,
    ...extra,
  }
}

export function workspaceGroupModule() {
  return {
    useWorkspaceGroupSubscription: () => ({
      ready: ref(true),
      populated: ref(ticketsList.populated),
      failed: ref(ticketsList.failed),
      retry: () => {},
    }),
  }
}

export function ticketsStoreModule() {
  return {
    useSyncTicketsStore: () => ({
      all: () => ref(ticketsList.tickets),
      byId: () => computed(() => null),
      patchPlan: async () => {},
      bulkMoveToWorkflowState: async () => {},
      bulkPatchKanbanFields: async () => {},
    }),
  }
}

export function authStoreModule() {
  return {
    useAuthStore: () => ({ user: { uuid: ME }, isAdmin: true, isTechnician: true }),
  }
}

export function savedViewsStoreModule() {
  return {
    useSavedViewsStore: () => ({
      viewsForProject: () => ref(ticketsList.saved),
      loadStatus: () => computed(() => ticketsList.savedStatus),
      ensureLoaded: async () => ticketsList.saved,
      create: async (body: Record<string, unknown>) => {
        ticketsList.created.push(body)
        return { uuid: 'created-uuid', ...body }
      },
      update: async () => null,
      deleteView: async () => false,
    }),
  }
}

export function knowledgeGapsModule() {
  return { useFlagTicketMutation: () => ({ mutateAsync: async () => {} }) }
}

export function stubModule(name: string) {
  return { default: defineComponent({ name, render: () => h('div') }) }
}

/** A row renderer: lists the ids of the cards it's handed. */
export function rowsModule(name: string) {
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
}

/** The header: renders what it is told as JSON in `[data-header]`. */
export function headerModule() {
  return {
    default: defineComponent({
      name: 'TicketsHeader',
      props: {
        activeViewId: { type: String, default: '' },
        activeFacets: { type: Array, default: () => [] },
        allViewItems: { type: Array, default: () => [] },
        overflowItems: { type: Array, default: () => [] },
        summarySegments: { type: Array, default: () => [] },
        filterTitle: { type: String, default: '' },
        filterAssignee: { type: Set, default: () => new Set() },
        filterRequester: { type: Set, default: () => new Set() },
        filterSla: { type: Set, default: () => new Set() },
        filterPriority: { type: Set, default: () => new Set() },
        canSaveView: { type: Boolean, default: true },
      },
      emits: ['select-view', 'save-as-view', 'toggle-filter', 'set-filter-text', 'clear-filter', 'set-group-by'],
      render() {
        return h('div', { 'data-header': '1' }, JSON.stringify({
          view: this.activeViewId,
          facets: this.activeFacets,
          menu: (this.allViewItems as Array<{ id: string }>).map((i) => i.id),
          title: this.filterTitle,
          assignee: [...(this.filterAssignee as Set<string>)],
          requester: [...(this.filterRequester as Set<string>)],
          sla: [...(this.filterSla as Set<string>)],
          priority: [...(this.filterPriority as Set<string>)],
          segments: (this.summarySegments as Array<{ label: string }>).map((s) => s.label),
          canSaveView: this.canSaveView,
        }))
      },
    }),
  }
}

export interface MountedList {
  wrapper: VueWrapper
  router: Router
}

export function listRouter(): Router {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/tickets', name: 'tickets', component: { render: () => null } },
      { path: '/tickets/:number(\\d+)', name: 'ticket-view', component: { render: () => null } },
      { path: '/other', name: 'other', component: { render: () => null } },
    ],
  })
}

/** Rows the list renders, as ticket ids in render order. */
export function shownIds(w: VueWrapper): number[] {
  return w.findAll('[data-rows] li').map((li) => Number(li.text()))
}

export function headerState(w: VueWrapper): {
  view: string
  facets: string[]
  menu: string[]
  title: string
  assignee: string[]
  requester: string[]
  sla: string[]
  priority: string[]
  segments: string[]
  canSaveView: boolean
} {
  return JSON.parse(w.find('[data-header]').text())
}

export async function settle(): Promise<void> {
  await flushPromises()
  await flushPromises()
}

/** A router whose list route renders `list`, kept alive the way AppShell
 *  keeps it, so leaving the list deactivates it rather than unmounting it. */
export function keptAliveRouter(list: Component): Router {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/tickets', name: 'tickets', component: list },
      { path: '/tickets/:number(\\d+)', name: 'ticket-view', component: { name: 'TicketPage', render: () => h('p', 'ticket page') } },
    ],
  })
}

/** The app shell's outlet: a RouterView whose list is cached by KeepAlive. */
export const KeptAliveShell = defineComponent({
  name: 'KeptAliveShell',
  render() {
    return h(RouterView, null, {
      default: ({ Component: view }: { Component: Component }) =>
        h(KeepAlive, { include: ['TicketsListView'] }, [view ? h(view) : null]),
    })
  },
})
