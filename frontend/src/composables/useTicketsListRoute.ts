/**
 * The ticket list's URL, read as state and kept in step with it.
 *
 * The URL is the source of truth for which view shows and which chips
 * narrow it: a link (built by `ticketListLink`) can land on the list at
 * any time, including on a cached instance (the list is kept alive), so
 * the reading is a watcher, not a mount hook. A URL with unknown params,
 * values a chip can't hold, or no view is replaced by its canonical form.
 * Chip edits go back into the URL with `replace`, so the back button
 * leaves the list rather than stepping through each filter tweak.
 *
 * While another page shows (a ticket opened from the list), the list
 * keeps its last reading and leaves that page's URL alone.
 */
import { onScopeDispose, ref, shallowRef, watch, type Ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { chipsAreEmpty, chipsEqual, type ChipState } from '@nosdesk/core/sync/views/chips'
import {
  hasChipParams,
  isCanonicalQuery,
  parseTicketListQuery,
  ticketListQuery,
  TICKET_LIST_ROUTE_NAME,
  type ParsedTicketListQuery,
} from '@/utils/ticketListLink'

export interface ChipStateSource {
  chips: Readonly<Ref<ChipState>>
  setChips: (chips: ChipState) => void
}

export interface TicketsListRoute {
  /** The list's reading of its URL. */
  parsed: Readonly<Ref<ParsedTicketListQuery>>
  /** Set a saved view's chips on every navigation that opens it by a
   *  link carrying none of its own. Chips cleared on the list (its own URL
   *  write) stay cleared until a link opens the view again. */
  followViewChips: (view: Readonly<Ref<ViewWithChips>>) => void
}

export interface ViewWithChips {
  id: string
  chips?: ChipState
  /** A view still loading (or missing) is not opened yet. */
  unresolved?: true
}

export function useTicketsListRoute(filters: ChipStateSource): TicketsListRoute {
  const route = useRoute()
  const router = useRouter()
  const authStore = useAuthStore()
  const onList = () => route.name === TICKET_LIST_ROUTE_NAME
  const read = (query: typeof route.query) =>
    parseTicketListQuery(query, { currentUserUuid: authStore.user?.uuid ?? null })

  const parsed = shallowRef<ParsedTicketListQuery>(read(onList() ? route.query : {}))

  // Queries the list wrote itself, oldest first, until each lands. Their
  // chips are already in the list, and may be behind it by then (a
  // keystroke since), so landing one updates the reading but leaves the
  // chips alone. One landing drops those written before it, which a newer
  // write cancelled.
  let written: string[] = []
  // The view whose saved chips the last link asked for, until they're set.
  const wantViewChips = ref<string | null>(null)
  const keyOf = (query: Record<string, unknown>) =>
    JSON.stringify(Object.keys(query).sort().map((k) => [k, query[k]]))

  watch(
    () => [route.name, route.query] as const,
    () => {
      if (!onList()) return
      const next = read(route.query)
      parsed.value = next
      const own = written.indexOf(keyOf(route.query))
      if (own >= 0) {
        written = written.slice(own + 1)
      } else {
        // A link from elsewhere: it says what the chips are, or, carrying
        // none, asks for the view's own.
        written = []
        filters.setChips(next.chips)
        wantViewChips.value = hasChipParams(route.query) ? null : next.view
      }
      if (!isCanonicalQuery(route.query, next.canonical)) {
        void router.replace({ query: next.canonical })
      }
    },
    { immediate: true },
  )

  // A navigation in flight (a ticket opened from the list) is not the
  // list's to cancel: a chip write waits for it to end, and is dropped if
  // it took the list off screen.
  let pendingTo: string | null = null
  let writeOwed = false
  const settled = (to: { fullPath: string }) => {
    if (to.fullPath !== pendingTo) return // route-path-compare: two navigations' own fullPaths, both carrying the slug
    pendingTo = null
    if (writeOwed) {
      writeOwed = false
      writeChips()
    }
  }
  const stops = [
    router.beforeEach((to) => {
      pendingTo = to.fullPath
    }),
    router.afterEach((to) => settled(to)),
    router.onError((_error, to) => settled(to)),
  ]
  onScopeDispose(() => stops.forEach((stop) => stop()))

  function writeChips(): void {
    if (!onList()) return
    if (pendingTo != null) {
      writeOwed = true
      return
    }
    const current = parsed.value
    const chips = filters.chips.value
    if (chipsEqual(current.chips, chips)) return
    const query = ticketListQuery({
      view: current.view,
      chips,
      window: current.window,
      scope: current.scope,
    })
    written.push(keyOf(query))
    void router.replace({ query })
  }

  watch(filters.chips, writeChips)

  function followViewChips(view: Readonly<Ref<ViewWithChips>>): void {
    // A view still loading keeps the ask until it resolves. Only a
    // navigation onto the list asks, and chips set while the list is off
    // screen are not written anywhere (see writeChips).
    watch(
      () => [wantViewChips.value, view.value.id, view.value.chips, view.value.unresolved] as const,
      ([want, id, chips, unresolved]) => {
        if (unresolved || want !== id) return
        wantViewChips.value = null
        if (chips && !chipsAreEmpty(chips)) filters.setChips(chips)
      },
      { immediate: true },
    )
  }

  return { parsed, followViewChips }
}
