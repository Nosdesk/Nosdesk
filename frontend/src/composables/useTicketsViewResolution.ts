/**
 * Resolves the active ticket view from the URL + saved-views
 * store. The URL is read by `useTicketsListRoute`, which also
 * canonicalises it (a URL naming no view gets the default one), so
 * reload + share-link navigation always lands on the view that
 * just rendered.
 *
 * Resolution precedence:
 *   1. `?view=` matches a built-in view id           -> built-in
 *   2. `?view=` matches a saved-view uuid            -> saved
 *   3. otherwise the view can't be shown: loading, failed or
 *      not-found (see ViewResolution), never another view
 *
 * The earlier "workspace default saved view (is_default)" tier was
 * removed 2026-05-09 along with the `is_default` column itself —
 * see `models::SavedView` for the rationale. There is now exactly
 * one default (MY_OPEN, with smart fall-through to ALL_ACTIVE in
 * TicketsListView when empty), no per-saved-view default-promotion.
 *
 * Saved views the user can switch into are filtered to list /
 * calendar shapes only — board / gantt / cycles live on
 * different routes.
 */
import { computed, type ComputedRef } from 'vue'
import { useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useSavedViewsStore } from '@/stores/savedViews'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'
import { ticketListLink } from '@/utils/ticketListLink'
import type { TicketsListRoute } from '@/composables/useTicketsListRoute'
import { compactChips, normaliseChips, type ChipState } from '@nosdesk/core/sync/views/chips'
import { filterForSaving, savedViewBase } from '@nosdesk/core/sync/views/savedViewBase'
import { unsupportedFilterParts } from '@nosdesk/core/sync/views/filterSchema'
import {
  ALL_TICKETS_VIEW,
  BUILTIN_VIEWS,
  findBuiltinView,
  isDashboardBuiltinViewId,
  resolveDashboardViewFilter,
  type BuiltInView,
} from '@nosdesk/core/sync/views/builtinViews'
import type { ViewSwitcherItem } from '@/components/views/ViewSwitcher.vue'
import type { ViewTabItem } from '@/components/views/TicketsViewTabs.vue'
import type { IconName } from '@/components/common/icons'
import type { SavedView } from '@/services/savedViewsService'
import type {
  AgendaViewShape,
  CalendarViewShape,
  FilterState,
  ListViewShape,
  ViewShape,
} from '@nosdesk/core/sync/views/types'

export interface ResolvedView {
  id: string
  name: string
  description: string
  shape: ListViewShape | AgendaViewShape | CalendarViewShape
  filter: FilterState
  source: 'builtin' | 'saved'
  uuid?: string
  /** The built-in a saved view stands for; its filter is the built-in's. */
  baseViewId?: string
  /** A saved view's chips, set on the list when the view opens. */
  chips?: ChipState
  /** Set when the URL's view isn't one the list can show (see
   *  `ViewResolution`): the view then matches no ticket. */
  unresolved?: true
}

/**
 * Whether the URL's view could be shown. A saved view the list can't
 * find is `loading` until saved views have loaded, `failed` when they
 * couldn't be, and `not-found` once they have and it isn't among them
 * (deleted, never existed, or a shape the list doesn't draw, such as a
 * board). A saved view whose filter has parts outside the filter
 * schema is `unsupported`. The list says so rather than showing another
 * view in its place.
 */
export type ViewResolution =
  | { status: 'ok' }
  | { status: 'loading' }
  | { status: 'failed'; retry: () => void }
  | { status: 'not-found' }
  | { status: 'unsupported'; parts: string[] }

/** The filter "Save as view" stores for the shown view and chips. A
 *  built-in (or a saved copy of one) is stored by reference. */
export function savedFilterFor(view: ResolvedView, chips: ChipState): FilterState {
  const baseViewId = view.source === 'builtin' ? view.id : view.baseViewId
  return filterForSaving(view.filter, baseViewId, compactChips(chips))
}

export interface UseTicketsViewResolution {
  activeView: ComputedRef<ResolvedView>
  resolution: ComputedRef<ViewResolution>
  savedViews: ComputedRef<SavedView[]>
  /** The PRIMARY built-in views, surfaced as a one-click tab strip
   * in the header (My Open / My day / All Active / Triage, the
   * daily drivers). The remaining built-ins live behind the
   * `overflowItems` dropdown so the strip can't sprawl horizontally
   * past four tabs no matter how many built-ins ship. */
  tabItems: ComputedRef<ViewTabItem[]>
  /** Desktop "Views ▾" dropdown contents at lg+: the NON-primary
   * built-ins (icon-differentiated, no group heading) plus saved
   * views grouped by scope (Workspace / Project / Private).
   * Deliberately excludes the primary built-ins — those are always
   * visible as tabs, so listing them here too would be redundant and
   * would make the dropdown trigger read the active view's name even
   * when a tab is lit. */
  overflowItems: ComputedRef<ViewSwitcherItem[]>
  /** The full view set (every built-in, icon-differentiated and
   * ungrouped, then saved views grouped by scope) for the single
   * mobile dropdown, where there's no room for a tab strip. */
  allViewItems: ComputedRef<ViewSwitcherItem[]>
  selectViewById: (id: string) => void
}

/** The built-ins promoted to one-click tabs. Everything else falls
 * through to the "Views ▾" overflow dropdown. Kept as a Set so the
 * tab / overflow split is a single source of truth. */
const PRIMARY_VIEW_IDS = new Set<string>([
  'my-open',
  'my-day',
  'all-active',
  'triage',
])


export function useTicketsViewResolution(listRoute: TicketsListRoute): UseTicketsViewResolution {
  const router = useRouter()
  const fluent = useFluent()
  const t = (k: string, fallback: string): string => fluent.$t(k) || fallback

  function fromBuiltin(view: BuiltInView): ResolvedView {
    return {
      id: view.id,
      name: t(view.nameKey, view.name),
      description: t(view.descriptionKey, view.description),
      shape: view.shape,
      filter: view.filter,
      source: 'builtin',
    }
  }

  function fromSaved(view: SavedView): ResolvedView {
    return {
      id: view.uuid,
      name: view.name,
      description: view.scope === 'private' ? 'Private view' : 'Workspace view',
      shape: view.shape as ListViewShape | AgendaViewShape | CalendarViewShape,
      filter: view.filter,
      source: 'saved',
      uuid: view.uuid,
    }
  }

  /** A saved view with its chips, showing the current filter of the
   *  built-in it is a copy of, when it is one. */
  function withBase(resolved: ResolvedView, view: SavedView): ResolvedView {
    const base = savedViewBase(view.filter, view.shape)
    return {
      ...resolved,
      filter: base ? base.filter : resolved.filter,
      baseViewId: base?.id,
      chips: normaliseChips(view.filter?.chips),
    }
  }

  /** Stands in for a view the list can't show: the URL's id, a list
   *  shape, and a filter no ticket matches.
   *  INTERIM(a ViewResolution that carries the view in 1.2, leaving no stand-in to guard) */
  function unresolvedView(id: string): ResolvedView {
    return {
      ...fromBuiltin(ALL_TICKETS_VIEW),
      id,
      name: '',
      description: '',
      filter: { ...ALL_TICKETS_VIEW.filter, predicate: { combinator: 'OR', children: [] } },
      source: 'saved',
      uuid: id,
      unresolved: true,
    }
  }

  const capabilities = useWorkspaceCapabilities()
  const savedViewsStore = useSavedViewsStore()
  const savedViewsRef = savedViewsStore.viewsForProject(null)

  const savedViewsStatus = savedViewsStore.loadStatus(null)

  // The saved views the list can show. The resolver and the view menus
  // both read this, so the menu never offers a view that won't open.
  const savedViews = computed<SavedView[]>(() =>
    savedViewsRef.value.filter((v) => {
      const shapeType = (v.shape as ViewShape | null)?.type
      return shapeType === 'list' || shapeType === 'agenda' || shapeType === 'calendar'
    }),
  )

  const lookup = computed<{ view: ResolvedView; resolution: ViewResolution }>(() => {
    const { view: requested, window, scope } = listRoute.parsed.value
    const builtin = findBuiltinView(requested)
    if (builtin) {
      const resolved = fromBuiltin(builtin)
      if (isDashboardBuiltinViewId(builtin.id)) {
        resolved.filter = resolveDashboardViewFilter(builtin.id, window?.from, window?.to, scope)
      }
      return { view: resolved, resolution: { status: 'ok' } }
    }
    const saved = savedViews.value.find((v) => v.uuid === requested)
    if (saved) {
      const parts = unsupportedFilterParts(saved.filter)
      if (parts.length > 0) {
        return { view: unresolvedView(requested), resolution: { status: 'unsupported', parts } }
      }
      return { view: withBase(fromSaved(saved), saved), resolution: { status: 'ok' } }
    }
    const status = savedViewsStatus.value
    const resolution: ViewResolution =
      status === 'loaded' ? { status: 'not-found' }
      : status === 'failed' ? { status: 'failed', retry: () => void savedViewsStore.ensureLoaded(null) }
      : { status: 'loading' }
    return { view: unresolvedView(requested), resolution }
  })

  const activeView = computed<ResolvedView>(() => lookup.value.view)
  const resolution = computed<ViewResolution>(() => lookup.value.resolution)

  listRoute.followViewChips(activeView)

  // Each built-in tab gets a slice-specific icon, not a shape
  // hint. Three list-shape views all painted with the same `list`
  // glyph defeats the differentiation icons are supposed to
  // provide; the goal is at-a-glance recognition of WHICH slice
  // you're on, not what renderer it uses.
  //
  //   me      — single user silhouette ("mine")
  //   clock   - the day's work, by when it is due
  //   list    — queue of items ("everything in motion")
  //   ticket  — stub-and-tear ticket ("every ticket, all statuses")
  //   user    — generic person placeholder ("needs an assignee")
  //   warning — triangle ("past due, needs attention")
  //   inbox   — unsorted incoming tray
  //   calendar— tickets placed on dates
  const TAB_ICON: Record<string, IconName> = {
    'my-open': 'me',
    'my-day': 'clock',
    'all-active': 'list',
    'all-tickets': 'ticket',
    'unassigned': 'user',
    'overdue': 'warning',
    'triage': 'inbox',
    'awaiting-approval': 'checkCircle',
    'calendar': 'calendar',
  }

  // Only the primary built-ins become tabs; the rest fall through
  // to the overflow dropdown (see PRIMARY_VIEW_IDS). Filtering off
  // BUILTIN_VIEWS keeps the tab order aligned with the canonical
  // view ordering.
  const tabItems = computed<ViewTabItem[]>(() =>
    BUILTIN_VIEWS.filter((v) => PRIMARY_VIEW_IDS.has(v.id)).map((v) => ({
      id: v.id,
      name: t(v.nameKey, v.name),
      // Fallback to a shape hint for any future built-in that
      // ships before we pick a bespoke icon for it.
      icon: TAB_ICON[v.id] ?? (v.shape.type === 'calendar' ? 'calendar' : 'list'),
    })),
  )

  /** Built-ins as switcher rows. No group heading — the per-slice
   * icon does the differentiating, which avoids lonely one-item
   * sections (e.g. a "Calendar" heading over a single row).
   * `include` lets the overflow menu drop the primary views (already
   * tabs) while the mobile menu keeps the full set. */
  function builtinSwitcherItems(
    include: (v: BuiltInView) => boolean,
  ): ViewSwitcherItem[] {
    return BUILTIN_VIEWS.filter(include)
      .filter((v) => v.id !== 'awaiting-approval' || capabilities.approvalsEnabled.value)
      .map((v) => ({
      id: v.id,
      name: t(v.nameKey, v.name),
      icon: TAB_ICON[v.id] ?? (v.shape.type === 'calendar' ? 'calendar' : 'list'),
      editable: false,
    }))
  }

  const savedSwitcherItems = computed<ViewSwitcherItem[]>(() => {
    const items: ViewSwitcherItem[] = []
    const groupLabel = {
      workspace: 'Workspace',
      project: 'Project',
      private: 'Private',
    } as const
    for (const scope of ['workspace', 'project', 'private'] as const) {
      const subset = savedViews.value.filter((v) => v.scope === scope)
      for (const v of subset) {
        // Saved views fall back to a shape-hint icon (list / calendar)
        // since they have no bespoke slice glyph.
        const shapeType = (v.shape as ViewShape | null)?.type
        items.push({
          id: v.uuid,
          name: v.name,
          icon: shapeType === 'calendar' ? 'calendar' : 'list',
          group: groupLabel[scope],
          editable: true,
        })
      }
    }
    return items
  })

  // Desktop overflow: non-primary built-ins (Queues / Calendar) +
  // saved views. Excludes primary built-ins by design.
  const overflowItems = computed<ViewSwitcherItem[]>(() => [
    ...builtinSwitcherItems((v) => !PRIMARY_VIEW_IDS.has(v.id)),
    ...savedSwitcherItems.value,
  ])

  // Mobile: the whole catalogue in one dropdown (no tab strip there).
  const allViewItems = computed<ViewSwitcherItem[]>(() => [
    ...builtinSwitcherItems(() => true),
    ...savedSwitcherItems.value,
  ])

  // Switching view starts it clean: the chips set on the last view go,
  // so they can't narrow the new one to "No tickets match" unseen.
  function selectViewById(id: string): void {
    router.push(ticketListLink({ view: id }))
  }

  return {
    activeView,
    resolution,
    savedViews,
    tabItems,
    overflowItems,
    allViewItems,
    selectViewById,
  }
}
