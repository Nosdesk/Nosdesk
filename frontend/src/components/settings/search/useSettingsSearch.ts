/**
 * One settings search, for any surface that shows it (the admin index, the
 * admin sidebar, personal Settings). The person types; the results are the
 * settings and pages they may reach here, best first; the arrow keys move
 * through them and Enter opens one.
 *
 * The input is a combobox over a listbox (WAI-ARIA 1.2): focus stays in the
 * input, `aria-activedescendant` names the active result.
 *
 * `/` focuses the search, as it does on the ticket list, unless the person is
 * typing somewhere already. With more than one surface mounted (the sidebar
 * and the admin index), the first one on screen takes it.
 */
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useAuthStore } from '@/stores/auth'
import {
  getControlPlaneUrl,
  isHostedDeployment,
  isIdentityExternallyManaged,
} from '@nosdesk/core/services/instanceConfig'
import { openExternalUrl } from '@/platform'
import { defaultLocaleText } from '@/i18n'
import { workspacePath } from '@/router/workspaceRouting'
import { requestSettingTarget } from '@/composables/useSettingTarget'
import {
  adminNavGroups,
  adminNavItemHref,
  filterAdminNavGroupsForRole,
} from '@/components/admin/adminNavData'
import {
  SETTINGS_INDEX,
  entryLocation,
  findSettings,
  visibleSettingsIndex,
  type SettingsSearchEntry,
} from './settingsIndex'

let uid = 0

/** Marks a settings search input, for the `/` shortcut to find. */
const SEARCH_INPUT_ATTR = 'data-settings-search'

function typingSomewhere(target: EventTarget | null): boolean {
  const t = target as HTMLElement | null
  if (!t) return false
  const tag = t.tagName
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || t.isContentEditable
}

/** `/` from anywhere on a settings page, not while typing: focus the first
 *  settings search on screen. Returns whether it did. */
export function focusSettingsSearchOnSlash(event: KeyboardEvent, root: ParentNode = document): boolean {
  if (event.key !== '/' || event.defaultPrevented) return false
  if (event.ctrlKey || event.metaKey || event.altKey) return false
  if (typingSomewhere(event.target)) return false
  const input = Array.from(root.querySelectorAll<HTMLInputElement>(`input[${SEARCH_INPUT_ATTR}]`)).find(
    (el) => el.getClientRects().length > 0,
  )
  if (!input) return false
  event.preventDefault()
  input.focus()
  return true
}

export function useSettingsSearch() {
  const fluent = useFluent()
  const router = useRouter()
  const authStore = useAuthStore()
  const listId = `settings-search-${++uid}`

  const query = ref('')
  const activeIndex = ref(-1)

  const workspaceEntries = computed(() =>
    filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: authStore.isAdmin,
      isAuditReviewer: authStore.isAuditReviewer,
      isPlatformAdmin: authStore.isPlatformAdmin,
      isHosted: isHostedDeployment(),
      isOwner: authStore.isOwner,
      controlPlaneUrl: getControlPlaneUrl(),
    }).flatMap((g) => g.items),
  )

  const visible = computed(() =>
    visibleSettingsIndex(SETTINGS_INDEX, {
      workspaceEntries: workspaceEntries.value,
      identityManaged: isIdentityExternallyManaged(authStore.user),
      isOwner: authStore.isOwner,
      isAdmin: authStore.isAdmin,
    }),
  )

  // fluent-vue answers a missing key with the key; the search drops those.
  // Matches first, then a topic's related suggestions (`settingsTopics.ts`).
  const results = computed(() =>
    findSettings(visible.value, query.value, (k) => fluent.$t(k), defaultLocaleText),
  )
  /** Where the related suggestions start in `results`, or -1. */
  const relatedStart = computed(() => results.value.findIndex((r) => r.related))
  const hasQuery = computed(() => query.value.trim().length > 0)

  watch(query, () => {
    activeIndex.value = results.value.length > 0 ? 0 : -1
  })

  const optionId = (i: number) => `${listId}-${i}`
  const activeDescendant = computed(() => (activeIndex.value >= 0 ? optionId(activeIndex.value) : undefined))

  function open(entry: SettingsSearchEntry): void {
    const to = entryLocation(entry)
    if (to) {
      const current = router.currentRoute.value
      // Already there by the router's account: land on the row again. The
      // query and hash are what follows the path in `fullPath`.
      const rest = current.fullPath ? current.fullPath.slice(current.path.length) : current.hash
      const here = `${workspacePath(current)}${rest}`
      if (here === to) requestSettingTarget()
      else void router.push(to)
    } else if (entry.registryEntry) {
      void openExternalUrl(adminNavItemHref(entry.registryEntry, getControlPlaneUrl()))
    }
    query.value = ''
  }

  function onKeydown(event: KeyboardEvent): void {
    const n = results.value.length
    if (event.key === 'ArrowDown' && n > 0) {
      event.preventDefault()
      activeIndex.value = (activeIndex.value + 1) % n
    } else if (event.key === 'ArrowUp' && n > 0) {
      event.preventDefault()
      activeIndex.value = (activeIndex.value - 1 + n) % n
    } else if (event.key === 'Enter' && activeIndex.value >= 0 && activeIndex.value < n) {
      event.preventDefault()
      open(results.value[activeIndex.value].entry)
    } else if (event.key === 'Escape' && query.value) {
      event.preventDefault()
      query.value = ''
    }
  }

  function clear(): void {
    query.value = ''
  }

  function setActive(i: number): void {
    activeIndex.value = i
  }

  /** Attributes for the search input. */
  const inputAttrs = computed(() => ({
    role: 'combobox',
    'aria-autocomplete': 'list' as const,
    'aria-expanded': hasQuery.value,
    'aria-controls': listId,
    'aria-activedescendant': activeDescendant.value,
    [SEARCH_INPUT_ATTR]: '',
  }))

  const onSlash = (event: KeyboardEvent) => {
    focusSettingsSearchOnSlash(event)
  }
  onMounted(() => window.addEventListener('keydown', onSlash))
  onBeforeUnmount(() => window.removeEventListener('keydown', onSlash))

  return {
    query,
    results,
    relatedStart,
    hasQuery,
    activeIndex,
    listId,
    optionId,
    inputAttrs,
    onKeydown,
    open,
    clear,
    setActive,
  }
}

export type SettingsSearch = ReturnType<typeof useSettingsSearch>
