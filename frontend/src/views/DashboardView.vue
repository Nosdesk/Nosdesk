<script setup lang="ts">
import { computed, onMounted, provide, ref, watch } from 'vue'
import { onBeforeRouteLeave, useRouter, type NavigationGuardNext } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useAuthStore } from '@/stores/auth'
import { useDashboardGreeting } from '@/composables/useDashboardGreeting'
import { useDashboardLayoutStore } from '@/stores/dashboardLayout'
import {
  DASHBOARD_STATS_KEY,
  useDashboardStats,
} from '@/composables/useDashboardStats'
import { useCreateTicketAction } from '@/composables/useCreateTicketAction'
import { useSyncTicketsStore } from '@/sync/stores/tickets'
import { useWorkspaceGroupSubscription } from '@/sync/useWorkspaceGroup'
import { useDashboardLiveRefresh } from '@/composables/useDashboardLiveRefresh'
import DashboardGrid from './dashboard/DashboardGrid.vue'
import DashboardEditBar from './dashboard/DashboardEditBar.vue'
import TimeRangeChipCluster from './dashboard/chrome/TimeRangeChipCluster.vue'
import CompareToggle from './dashboard/chrome/CompareToggle.vue'
import Icon from '@/components/common/Icon.vue'
import ConfirmModal from '@/components/common/ConfirmModal.vue'
import PullToRefresh from '@/components/common/PullToRefresh.vue'
import { useDashboardKeybindings } from '@/composables/useDashboardKeybindings'
import { widgetById, type ChromeDependency } from './dashboard/widgets'
import { DEFAULT_TICKET_VIEW, ticketListLink } from '@/utils/ticketListLink'

const authStore = useAuthStore()
const dashboardLayout = useDashboardLayoutStore()
const fluent = useFluent()

// Single shared stats query for all stat-bearing widgets. The
// coordinator collects `dataNeeds` from active widgets and fires
// one /api/dashboard/stats request that serves them all. Widgets
// inject the handle via `useInjectedDashboardStats()`.
const dashboardStats = useDashboardStats()
provide(DASHBOARD_STATS_KEY, dashboardStats)

// Manual re-fetch, bound to the R keybinding. The regular widgets
// re-fetch via useDashboardStats; chart-backed widgets refetch their
// own queries. (Pinia Colada already does cache-first SWR, so this is
// just an explicit "refresh now" for the impatient.)
function refreshPage(): void {
  dashboardStats.refetch?.()
}

// First name only; the greeting template substitutes `{0}`.
// "Guest" fallback fires on the rare race where the dashboard
// mounts before /auth/me settles — falls through to the active
// locale's word for guest.
const username = computed(() => {
  if (!authStore.user?.name) return fluent.$t('dashboard-guest-fallback')
  return authStore.user.name.split(' ')[0]
})

// Dropped `subtitle` from the destructure — the dashboard's KPI
// row carries the actionable numbers directly, so a generic
// "Welcome to your Nosdesk dashboard" subtitle was filler.
const { currentTheme, formattedGreeting } = useDashboardGreeting(username)

// The dashboard layout depends on the user's role (technician/admin
// vs end-user widget sets differ entirely). The store is created at
// module-load time with `auth.user === null`, so its initial layout
// is the end-user default. If we render the grid against that and
// auth then resolves to an admin, every admin-only widget mounts
// fresh in a second render — which is what caused the
// Unassigned-queue / Assigned-tickets "doesn't load half the time"
// race: the role-swap remount fires concurrent fetches against an
// auth state still settling.
//
// `authReady` gates the grid on `auth.user.uuid` being set, so the
// grid only mounts once with the correct role. The watch below
// still reloads the layout if the user object re-arrives later
// (SSO refresh, profile refetch).
const authReady = computed(() => !!authStore.user?.uuid)

onMounted(() => dashboardLayout.loadFromUser())
watch(() => authStore.user?.uuid, () => dashboardLayout.loadFromUser())

// A workspace that has never had a ticket lands on the queue instead
// (docs/plans/first-run.md slice 4): nine empty tiles answer none of a
// new admin's questions, the queue's first-run state does. The pool holds
// every ticket in every state, so "empty, and reflecting the server" is
// the whole condition; no flag to persist, and the dashboard is back the
// moment a ticket exists. Staff only: end users have no queue to land on.
const router = useRouter()
const ticketsStore = useSyncTicketsStore()
const pool = ticketsStore.all()
const { populated } = useWorkspaceGroupSubscription()
watch(
  [populated, () => pool.value.length, () => authStore.isTechnician],
  ([known, count, staff]) => {
    if (known && count === 0 && staff) void router.replace(ticketListLink({ view: DEFAULT_TICKET_VIEW }))
  },
  { immediate: true },
)

function enterEditMode() {
  dashboardLayout.beginEdit()
}

// Navigate-away guard: when leaving with pending edits, defer the
// navigation and surface the styled ConfirmModal instead of a native
// window.confirm. The guard stows its `next` resolver in
// `pendingLeave`; the modal's confirm/cancel handlers resolve it.
// Discard semantics on confirm (they chose to lose the changes);
// cancel keeps them on the dashboard so they can hit Done.
const pendingLeave = ref<NavigationGuardNext | null>(null)
const showLeaveConfirm = computed(() => pendingLeave.value !== null)

onBeforeRouteLeave((_to, _from, next) => {
  if (!dashboardLayout.isDirty) {
    next()
    return
  }
  pendingLeave.value = next
})

function confirmLeave() {
  dashboardLayout.discard()
  const next = pendingLeave.value
  pendingLeave.value = null
  next?.()
}

function cancelLeave() {
  const next = pendingLeave.value
  pendingLeave.value = null
  next?.(false)
}

useCreateTicketAction()

// Single owner of the dashboard's live-refresh subscription. KPI
// tiles stay pure useQuery consumers; this invalidates their cache on
// ticket mutations so they refetch without each tile subscribing.
useDashboardLiveRefresh()

// Page chrome (TimeRange / Compare / Annotations) only renders when
// at least one visible widget on the active layout declares the
// matching dependency via its WidgetDef.chromeDependencies. A user
// whose layout has zero time-aware widgets sees a clean header
// rather than orphaned chrome that sets URL state nothing reads.
const activeChromeDeps = computed<ReadonlySet<ChromeDependency>>(() => {
  const set = new Set<ChromeDependency>()
  for (const entry of dashboardLayout.layout.widgets) {
    if (!entry.visible) continue
    const def = widgetById(entry.id)
    if (!def?.chromeDependencies) continue
    for (const dep of def.chromeDependencies) set.add(dep)
  }
  return set
})

// Section-anchor navigation (the AnchorRail sidebar from the parent
// plan's decision 23) is unmounted in v1. The dashboard has too few
// logical sections to justify a nav rail, and removing it gives the
// canvas the full xl-viewport width. The composables that drive it
// (useAnchorScroll + sections.ts) stay in the repo so v1.1 can
// reintroduce them alongside the per-section analytics widgets.
useDashboardKeybindings({
  onEditMode: enterEditMode,
  onRefresh: refreshPage,
})

// Pull-to-refresh (Tauri app): the routed root is the scroll
// container (App.vue merges `h-full overflow-auto` onto it).
const rootEl = ref<HTMLElement | null>(null)
</script>

<template>
  <div ref="rootEl" class="flex flex-col h-full">
    <PullToRefresh :target="rootEl" />
    <div class="flex flex-col gap-3 p-4 sm:px-6 min-w-0">
      <!-- Chrome row: greeting (left), conditional time-range +
           compare + Edit (right). The time-range and compare controls
           render only when at least one visible widget on the active
           layout declares the matching dependency, so an empty canvas
           yields a clean header. -->
      <header class="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
        <div class="min-w-0 flex-1">
          <!-- h1-dashboard: 18px / 700 / -0.022em. Deliberately
               smaller than the metric-md KPI numerals on the canvas
               below so the data reads as the figure and the page
               header reads as the ground. -->
          <h1 class="text-lg font-bold tracking-tight text-primary flex items-center gap-3">
            <span v-if="currentTheme === 'red-horizon'" class="hal-eye flex-shrink-0" aria-hidden="true">
              <span class="hal-eye-inner"></span>
            </span>
            <span>{{ formattedGreeting }}</span>
          </h1>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <TimeRangeChipCluster v-if="activeChromeDeps.has('time-range')" />
          <CompareToggle v-if="activeChromeDeps.has('compare')" />
          <button
            v-if="!dashboardLayout.editMode"
            type="button"
            class="inline-flex items-center gap-1.5 rounded-md border border-default bg-surface px-2 py-1 text-xs text-secondary transition-colors hover:bg-surface-hover hover:text-primary"
            @click="enterEditMode"
          >
            <Icon name="rename" class="w-3.5 h-3.5" />
            <span>{{ $t('dashboard-edit-button') }}</span>
          </button>
        </div>
      </header>

      <DashboardEditBar v-if="dashboardLayout.editMode" />

      <DashboardGrid v-if="authReady" />
    </div>

    <ConfirmModal
      :show="showLeaveConfirm"
      variant="warning"
      :title="$t('dashboard-leave-confirm-title')"
      :message="$t('dashboard-leave-confirm-message')"
      :confirm-label="$t('dashboard-leave-confirm-label')"
      @confirm="confirmLeave"
      @close="cancelLeave"
    />
  </div>
</template>

<style scoped>
/* HAL 9000 eye — CSS only, only painted on the red-horizon theme. */
.hal-eye {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background:
    radial-gradient(
      circle at 50% 50%,
      transparent 0%,
      transparent 80%,
      #3a3a3a 81%,
      #1a1a1a 88%,
      #4a4a4a 92%,
      #2a2a2a 100%
    ),
    radial-gradient(
      circle at 50% 50%,
      transparent 0%,
      transparent 45%,
      #000000 46%,
      #050505 80%,
      transparent 81%
    ),
    radial-gradient(
      circle at 50% 50%,
      rgba(255, 120, 40, 0.95) 0%,
      rgba(255, 80, 0, 0.8) 18%,
      rgba(180, 40, 0, 0.6) 30%,
      rgba(100, 15, 0, 0.4) 42%,
      rgba(40, 5, 0, 0.3) 52%,
      rgba(10, 0, 0, 0.5) 60%,
      rgba(0, 0, 0, 0.8) 68%,
      rgba(0, 0, 0, 1) 75%
    ),
    #000;
  box-shadow:
    0 0 10px rgba(255, 80, 0, 0.5),
    inset 0 0 4px rgba(0, 0, 0, 1);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.hal-eye-inner {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: radial-gradient(
    circle at 35% 35%,
    #ffffff 0%,
    #ffe0aa 25%,
    #ff7700 60%,
    #cc4400 100%
  );
  box-shadow:
    0 0 3px rgba(255, 200, 100, 1),
    0 0 6px rgba(255, 120, 0, 1),
    0 0 12px rgba(255, 80, 0, 0.7);
  animation: hal-pulse 4s ease-in-out infinite;
}

@keyframes hal-pulse {
  0%, 100% {
    box-shadow:
      0 0 3px rgba(255, 200, 100, 1),
      0 0 6px rgba(255, 120, 0, 1),
      0 0 12px rgba(255, 80, 0, 0.7);
  }
  50% {
    box-shadow:
      0 0 4px rgba(255, 220, 150, 1),
      0 0 10px rgba(255, 140, 0, 1),
      0 0 20px rgba(255, 80, 0, 0.8);
  }
}

@media (min-width: 640px) {
  .hal-eye {
    width: 26px;
    height: 26px;
  }
}
</style>
