<!--
  DocumentationGapsView: queue of open knowledge gaps.

  Two-pane layout: left list of gaps ranked by impact_score, right
  detail panel for the currently-selected gap. Clicking a gap row
  routes to /documentation/gaps/:id (props mode) so the URL stays
  shareable; the detail panel reads the route param and fetches
  via useKnowledgeGap.

  Rows dismiss the way the notification inbox's do: a checkbox per
  row feeds the shared floating BulkActionBar, a dismiss button sits
  at the row's end, and every dismissal offers Undo in its toast.
-->
<script setup lang="ts">
import { personName } from '@nosdesk/core/utils/personName'
import { numberForTicketId } from '@/composables/useTicketNumberLookup'
import { ticketPath, ticketPathForId } from '@/utils/ticketNumbers'
import { computed, watch, ref } from 'vue'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { usePageTitle } from '@/composables/usePageTitle'
import Icon from '@/components/common/Icon.vue'
import PullToRefresh from '@/components/common/PullToRefresh.vue'
import { formatRelativeTime } from '@nosdesk/core/utils/dateUtils'
import SearchableDropdown from '@/components/common/SearchableDropdown.vue'
import Button from '@/components/common/Button.vue'
import IconButton from '@/components/common/IconButton.vue'
import Checkbox from '@/components/common/Checkbox.vue'
import BulkActionBar from '@/components/common/BulkActionBar.vue'
import { ToolbarButton } from 'reka-ui'
import { useBulkSelection } from '@/composables/useBulkSelection'
import { optimisticBulkAction } from '@/composables/optimisticBulkAction'
import {
  useKnowledgeGaps,
  useKnowledgeGap,
  useDismissGapsMutation,
  useReopenGapsMutation,
  useDetectClustersMutation,
  useResolveGapMutation,
  useWriteGapDocMutation,
  useGapTitle,
} from '@/composables/useKnowledgeGaps'
import type {
  KnowledgeGap,
  KnowledgeGapSignal,
} from '@nosdesk/core/services/knowledgeGapsService'
import { useSyncDocsStore } from '@nosdesk/core/sync/stores/documentation'
import { useToastStore } from '@nosdesk/core/stores/toast'

defineOptions({ name: 'DocumentationGapsView' })

const props = defineProps<{
  /** Route param when the URL is /documentation/gaps/:id. */
  id?: string
}>()

const route = useRoute()
const router = useRouter()

// Pull-to-refresh (Tauri app) binds to the master list pane (the
// primary mobile surface); defaults to the global re-sync.
const listScrollEl = ref<HTMLElement | null>(null)
const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)

usePageTitle({ title: () => t('docs-gaps-title') })

// List. A dismissed row leaves at once; Undo or a failed request brings it
// back. The refetch after the request settles makes it permanent.
const { gaps: listedGaps, isLoading: listLoading, refetch: refetchList } = useKnowledgeGaps()
const leaving = ref<Set<number>>(new Set())
const gaps = computed(() => listedGaps.value.filter((g) => !leaving.value.has(g.id)))

// Detail — driven by the route param.
const selectedId = computed<number | null>(() => {
  const raw = props.id ?? (route.params.id as string | undefined)
  if (!raw) return null
  const n = Number(raw)
  return Number.isFinite(n) ? n : null
})

const { gap: selectedGap, isLoading: detailLoading } = useKnowledgeGap(selectedId)

// On large viewports, jump to the top gap so the side-by-side
// detail pane isn't blank on first paint. On small viewports we
// stay on the list (the detail pane is hidden anyway, and an
// auto-jump would feel like a hijacked navigation).
watch([gaps, selectedId], ([list, current]) => {
  if (current !== null) return
  if (list.length === 0) return
  if (typeof window === 'undefined') return
  if (window.matchMedia('(min-width: 1024px)').matches) {
    router.replace({ name: 'documentation-gap-detail', params: { id: list[0].id } })
  }
})

const dismissMutation = useDismissGapsMutation()
const reopenMutation = useReopenGapsMutation()
const toast = useToastStore()

// Selection for bulk dismissal, as on the notification inbox.
const selection = useBulkSelection({
  items: gaps,
  cacheKey: computed(() => 'open'),
  totalCount: computed(() => gaps.value.length),
})
function toggleSelected(id: number, event: Event) {
  selection.toggle(String(id), event as MouseEvent)
}

function setLeaving(ids: number[], on: boolean) {
  const next = new Set(leaving.value)
  for (const id of ids) {
    if (on) next.add(id)
    else next.delete(id)
  }
  leaving.value = next
}

/** The gap to show once `ids` leave the list: the next one below the
 *  first of them, else the one above, else none. */
function neighbourOf(ids: number[]): number | null {
  const list = gaps.value
  const first = list.findIndex((g) => ids.includes(g.id))
  if (first < 0) return null
  const after = list.slice(first).find((g) => !ids.includes(g.id))
  const before = list.slice(0, first).reverse().find((g) => !ids.includes(g.id))
  return (after ?? before)?.id ?? null
}

/** Dismiss gaps from a row, the detail pane or the selection. The rows
 *  leave at once and the toast offers Undo. A gap that was open in the
 *  detail pane hands over to its neighbour. */
async function dismiss(ids: number[]) {
  if (ids.length === 0) return
  const showing = selectedId.value
  const handOver = showing !== null && ids.includes(showing) ? neighbourOf(ids) : undefined
  setLeaving(ids, true)
  selection.clear()
  if (handOver !== undefined) {
    if (handOver !== null) {
      router.replace({ name: 'documentation-gap-detail', params: { id: handOver } })
    } else {
      router.replace({ name: 'documentation-gaps' })
    }
  }
  try {
    await optimisticBulkAction({
      successTitle: t('docs-gaps-dismissed-toast', { count: ids.length }),
      errorTitle: t('docs-gaps-dismiss-failed', { count: ids.length }),
      do: async () => {
        await dismissMutation.mutateAsync(ids)
      },
      undo: async () => {
        await reopenMutation.mutateAsync(ids)
        setLeaving(ids, false)
      },
    })
  } catch {
    setLeaving(ids, false)
  }
}

function dismissSelected() {
  dismiss(selection.selectedIds.value.map(Number))
}
const docs = useSyncDocsStore()
const gapTitle = useGapTitle()

function statusLabel(status: string): string {
  switch (status) {
    case 'open':
      return t('docs-gaps-status-open')
    case 'drafting':
      return t('docs-gaps-status-drafting')
    case 'resolved':
      return t('docs-gaps-status-resolved')
    case 'dismissed':
      return t('docs-gaps-status-dismissed')
    default:
      return status
  }
}

// Write this doc: a draft page tied to the gap; publishing it resolves the gap.
const writeMutation = useWriteGapDocMutation()
async function writeDoc() {
  const gap = selectedGap.value
  if (!gap) return
  const page = await writeMutation.mutateAsync({ gapId: gap.id, title: gapTitle(gap) })
  if (!page) {
    toast.error(t('docs-gaps-write-failed'))
    return
  }
  router.push(`/documentation/${page.slug}`)
}

// The draft a drafting gap is being written in.
const draftPage = docs.pageById(() => selectedGap.value?.draft_page_id ?? null)

// Or resolve with a page that already exists.
const publishedPages = docs.pagesByStatus('published')
const resolvePageOptions = computed(() =>
  publishedPages.value
    .map((p) => ({ value: String(p.id), label: `${p.icon ?? '📄'} ${p.title}` }))
    .sort((a, b) => a.label.localeCompare(b.label)),
)
const resolvePageId = ref('')
watch(selectedId, () => {
  resolvePageId.value = ''
})
const resolveMutation = useResolveGapMutation()
async function resolveWithPage() {
  const gap = selectedGap.value
  if (!gap || !resolvePageId.value) return
  // The service returns null on failure rather than throwing.
  const resolved = await resolveMutation.mutateAsync({
    gapId: gap.id,
    pageId: Number(resolvePageId.value),
  })
  if (!resolved) {
    toast.error(t('docs-gaps-resolve-failed'))
    return
  }
  toast.success(t('docs-gaps-resolved-toast'))
  await refetchList()
  const remaining = gaps.value.filter((g) => g.id !== gap.id)
  if (remaining.length > 0) {
    router.replace({ name: 'documentation-gap-detail', params: { id: remaining[0].id } })
  } else {
    router.replace({ name: 'documentation-gaps' })
  }
}

const detectMutation = useDetectClustersMutation()
const detectMessage = ref<string | null>(null)

async function runDetection() {
  detectMessage.value = null
  const result = await detectMutation.mutateAsync(undefined)
  if (result) {
    const parts: string[] = []
    if (result.gaps_created > 0) parts.push(t('docs-gaps-detect-created', { count: result.gaps_created }))
    if (result.gaps_updated > 0) parts.push(t('docs-gaps-detect-updated', { count: result.gaps_updated }))
    if (result.gaps_retired > 0) parts.push(t('docs-gaps-detect-retired', { count: result.gaps_retired }))
    detectMessage.value = parts.length > 0 ? parts.join(', ') : t('docs-gaps-detect-no-results')
    await refetchList()
  }
}
const detecting = computed(() => detectMutation.asyncStatus.value === 'loading')

interface ClusterPayload {
  ticket_ids?: number[]
  sample_titles?: string[]
  category_name?: string | null
  device_model?: string | null
  channel_label?: string | null
  member_count?: number
}

function clusterPayload(signal: KnowledgeGapSignal): ClusterPayload {
  return (signal.payload ?? {}) as ClusterPayload
}

interface FailedSearchPayload {
  query_sample?: string
  /** Settled searches that found no doc. */
  count?: number
  /** How many people ran them. Absent on signals detected before searches
   *  carried a person. */
  people?: number
  first_seen?: string
  last_seen?: string
}

function failedSearchPayload(signal: KnowledgeGapSignal): FailedSearchPayload {
  return (signal.payload ?? {}) as FailedSearchPayload
}

interface StaleDocPayload {
  page_uuid?: string
  verified_at?: string
  verify_interval_days?: number
  days_stale?: number
  recent_ticket_ids?: number[]
}

function staleDocPayload(signal: KnowledgeGapSignal): StaleDocPayload {
  return (signal.payload ?? {}) as StaleDocPayload
}

/** A stale-doc signal's page (its `source_ref` is the page id), from the docs
 *  this reader can open. */
const pagesById = computed(() => new Map(docs.allPages.map((p) => [p.id, p])))
function stalePage(signal: KnowledgeGapSignal) {
  return pagesById.value.get(Number(signal.source_ref)) ?? null
}

/** A gap's main signal type: from the list response, or the detail's
 *  first signal. */
function gapKind(gap: KnowledgeGap): KnowledgeGapSignal['signal_type'] | undefined {
  return gap.primary_signal_type ?? gap.signals?.[0]?.signal_type
}

/** A gap's demand in its own unit ("2 searches", "5 tickets"): settled
 *  searches that found no doc, recent tickets for a stale doc, tickets
 *  otherwise. */
function impactText(gap: KnowledgeGap): string {
  const count = gap.impact_score
  const kind = gapKind(gap)
  if (kind === 'failed_search') return t('docs-gaps-impact-search-count', { count })
  if (kind === 'stale_doc') return t('docs-gaps-impact-recent-ticket-count', { count })
  return t('docs-gaps-impact-ticket-count', { count })
}

/** UI label for a signal type. Keeps copy decisions out of the
 *  template and makes 2b/2c/2d additions one line. */
function signalLabel(signal: Pick<KnowledgeGapSignal, 'signal_type'>): string {
  switch (signal.signal_type) {
    case 'manual_flag':
      return t('docs-gaps-signal-manual-flag')
    case 'ticket_cluster':
      return t('docs-gaps-signal-ticket-cluster')
    case 'failed_search':
      return t('docs-gaps-signal-failed-search')
    case 'stale_doc':
      return t('docs-gaps-signal-stale-doc')
    case 'ai_suggested':
      return t('docs-gaps-signal-ai-suggested')
    default:
      return signal.signal_type
  }
}
</script>

<template>
  <!--
    Two-pane layout follows the AdminLayout convention: the list
    sits in a left sidebar at lg+ and detail fills the rest. Below
    lg, only one pane is visible at a time, route-driven (list
    when no `:id`, detail when `:id` is set), with a Back link in
    the detail header so phone users can return to the list.
  -->
  <div class="bg-app flex flex-col lg:flex-row h-full">
    <PullToRefresh :target="listScrollEl" />
    <!-- Left: list pane.
         lg+: always visible as a 320px sidebar.
         Below lg: visible only when no gap is selected (the URL
         carries no :id) — when one is selected, the detail pane
         takes the full width. -->
    <aside
      class="flex flex-col flex-shrink-0 border-default overflow-hidden bg-app"
      :class="[
        'lg:w-80 lg:border-r lg:flex',
        selectedId !== null ? 'hidden' : 'flex flex-1',
      ]"
    >
      <!-- List header: one row of chrome. Title and count, then the
           refresh and back-to-docs actions at the end; the line under it
           says when the queue was checked, or what a refresh found. -->
      <div class="border-b border-default px-4 py-3 flex flex-col gap-1 flex-shrink-0">
        <!-- The actions wrap under the title once larger text leaves no room. -->
        <div class="flex flex-wrap items-center gap-2">
          <Icon name="warning" class="text-status-warning-ui flex-shrink-0" />
          <h2 class="min-w-0 text-base font-semibold text-primary truncate">{{ $t('docs-gaps-heading') }}</h2>
          <span v-if="!listLoading" class="text-xs text-tertiary bg-surface-alt px-2 py-0.5 rounded-full flex-shrink-0">
            {{ gaps.length }}
          </span>
          <div class="ml-auto flex items-center gap-1 flex-shrink-0">
            <IconButton
              icon="refresh"
              size="sm"
              data-testid="gaps-refresh"
              :label="detecting ? $t('docs-gaps-refreshing') : $t('docs-gaps-refresh')"
              :loading="detecting"
              @click="runDetection"
            />
            <RouterLink
              to="/documentation"
              class="text-xs text-secondary hover:text-primary transition-colors flex items-center gap-1 whitespace-nowrap px-1.5 py-1 rounded-md pointer-coarse:min-h-9"
            >
              <Icon name="chevronRight" size="xs" class="rotate-180" />
              {{ $t('docs-gaps-back-docs') }}
            </RouterLink>
          </div>
        </div>
        <p class="text-2xs text-tertiary" data-testid="gaps-status" aria-live="polite">
          {{ detectMessage ?? $t('docs-gaps-detect-schedule') }}
        </p>
      </div>

      <!-- Scrollable list -->
      <div ref="listScrollEl" class="flex-1 overflow-y-auto">
        <div v-if="listLoading" class="p-4 text-sm text-tertiary">{{ $t('docs-gaps-loading') }}&hellip;</div>
        <div v-else-if="gaps.length === 0" class="p-6 text-center text-sm text-tertiary">
          {{ $t('docs-gaps-empty') }}
        </div>
        <ul v-else class="divide-y divide-subtle">
          <li
            v-for="gap in gaps"
            :key="gap.id"
            data-testid="gap-row"
            class="group flex items-start gap-3 pl-4 pr-2 py-3 hover:bg-surface-hover transition-colors"
            :class="{
              'bg-accent/10 hover:bg-accent/15': selection.isSelected(String(gap.id)),
              'bg-surface-alt': selectedId === gap.id && !selection.isSelected(String(gap.id)),
            }"
          >
            <Checkbox
              :model-value="selection.isSelected(String(gap.id))"
              size="sm"
              class="mt-0.5"
              :aria-label="$t('docs-gaps-aria-select', { title: gapTitle(gap) })"
              @change="(e: Event) => toggleSelected(gap.id, e)"
            />
            <RouterLink
              :to="{ name: 'documentation-gap-detail', params: { id: gap.id } }"
              class="flex-1 min-w-0 flex flex-col gap-1 rounded focus:outline-none focus-visible:ring-2 focus-visible:ring-accent"
            >
              <div class="flex items-start justify-between gap-2">
                <p class="flex-1 min-w-0 text-sm text-primary font-medium truncate">
                  {{ gapTitle(gap) }}
                </p>
                <span class="flex-shrink-0 text-3xs px-1.5 py-0.5 rounded bg-surface text-tertiary whitespace-nowrap">
                  {{ impactText(gap) }}
                </span>
              </div>
              <div class="flex items-center justify-between gap-2 text-2xs text-tertiary">
                <span class="truncate">{{ gap.primary_signal_type ? signalLabel({ signal_type: gap.primary_signal_type }) : '' }}</span>
                <span v-if="gap.last_evidence_at" class="flex-shrink-0">
                  {{ formatRelativeTime(gap.last_evidence_at) }}
                </span>
              </div>
            </RouterLink>
            <IconButton
              icon="close"
              size="xs"
              :tooltip="false"
              class="flex-shrink-0 opacity-60 group-hover:opacity-100 focus-visible:opacity-100"
              :label="$t('docs-gaps-aria-dismiss', { title: gapTitle(gap) })"
              @click="dismiss([gap.id])"
            />
          </li>
        </ul>
      </div>
    </aside>

    <!-- Selection actions: the shared floating bar, as on the inbox. Below
         lg it goes with the list: over a gap's detail it would offer to
         dismiss rows that aren't on screen. -->
    <div data-testid="gaps-bulk" :class="selectedId !== null ? 'hidden lg:contents' : 'contents'">
    <BulkActionBar
      :selected-count="selection.selectedCount.value"
      :total-count="gaps.length"
      selection-copy-key="docs-gaps-selected-count"
      @select-all-matching="selection.toggleAllOnPage()"
      @clear="selection.clear()"
    >
      <template #actions>
        <ToolbarButton as-child>
          <button
            type="button"
            data-testid="gaps-dismiss-selected"
            class="flex items-center gap-1.5 rounded-full px-2.5 py-1.5 text-xs font-medium text-secondary transition-colors hover:bg-surface-hover hover:text-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-accent"
            @click="dismissSelected"
          >
            <Icon name="close" size="xs" />
            {{ $t('docs-gaps-dismiss') }}
          </button>
        </ToolbarButton>
      </template>
    </BulkActionBar>
    </div>

    <!-- Right: detail pane.
         lg+: always visible, takes remaining space.
         Below lg: visible only when a gap is selected. -->
    <section
      class="flex-1 min-w-0 overflow-y-auto"
      :class="[selectedId === null ? 'hidden lg:block' : 'block']"
    >
        <!-- Mobile back-to-list bar; hidden at lg+ where the
             sidebar makes the back affordance unnecessary. -->
        <div
          v-if="selectedId !== null"
          class="lg:hidden border-b border-default bg-app px-4 py-2.5"
        >
          <RouterLink
            :to="{ name: 'documentation-gaps' }"
            class="flex items-center gap-1.5 text-sm text-secondary hover:text-primary transition-colors"
          >
            <Icon name="chevronRight" size="xs" class="rotate-180" />
            {{ $t('docs-gaps-back-list') }}
          </RouterLink>
        </div>

        <div v-if="!selectedId" class="p-8 text-center text-sm text-tertiary">
          {{ $t('docs-gaps-select-prompt') }}
        </div>
        <div v-else-if="detailLoading" class="p-8 text-sm text-tertiary">{{ $t('docs-gaps-loading') }}&hellip;</div>
        <article v-else-if="selectedGap" class="max-w-3xl mx-auto p-4 sm:p-6 flex flex-col gap-6">
          <!-- Title + actions -->
          <header class="flex items-start justify-between gap-4 pb-4 border-b border-subtle">
            <div class="flex-1 min-w-0">
              <h1 class="text-xl font-semibold text-primary">{{ gapTitle(selectedGap) }}</h1>
              <p v-if="selectedGap.description" class="text-sm text-secondary mt-2">
                {{ selectedGap.description }}
              </p>
              <div class="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-2xs text-tertiary">
                <span>{{ $t('docs-gaps-status-label') }} <span class="text-secondary">{{ statusLabel(selectedGap.status) }}</span></span>
                <span class="text-secondary">{{ impactText(selectedGap) }}</span>
                <span v-if="selectedGap.last_evidence_at">
                  {{ $t('docs-gaps-last-evidence', { time: formatRelativeTime(selectedGap.last_evidence_at) }) }}
                </span>
              </div>
            </div>
            <button
              type="button"
              class="flex-shrink-0 text-xs px-3 py-1.5 rounded-md text-secondary hover:text-status-error hover:bg-status-error-muted transition-colors"
              @click="dismiss([selectedGap.id])"
            >
              {{ $t('docs-gaps-dismiss') }}
            </button>
          </header>

          <!-- Evidence -->
          <section class="flex flex-col gap-3">
            <h2 class="text-xs font-semibold uppercase tracking-wide text-tertiary">
              {{ $t('docs-gaps-evidence-heading') }}
            </h2>
            <ul v-if="selectedGap.signals && selectedGap.signals.length > 0" class="flex flex-col gap-2">
              <li
                v-for="signal in selectedGap.signals"
                :key="signal.id"
                class="rounded-lg border border-default bg-surface-alt px-3 py-2 flex items-start gap-3"
              >
                <Icon name="ticket" class="flex-shrink-0 mt-0.5 text-tertiary" />
                <div class="flex-1 min-w-0">
                  <div class="flex items-center justify-between gap-2 mb-1">
                    <span class="text-3xs uppercase tracking-wide text-tertiary">
                      {{ signalLabel(signal) }}
                    </span>
                    <span class="text-3xs text-tertiary">
                      {{ formatRelativeTime(signal.detected_at) }}
                    </span>
                  </div>

                  <!-- Cluster signal: the source is a fingerprint,
                       not a single ticket. Render the member ticket
                       list (sample titles + count remainder) and
                       the discriminating facets. -->
                  <template v-if="signal.signal_type === 'ticket_cluster'">
                    <p class="text-sm text-primary">
                      <template v-if="clusterPayload(signal).category_name">
                        {{ clusterPayload(signal).category_name }}
                      </template>
                      <template v-else>{{ $t('docs-gaps-cluster-fallback') }}</template>
                      <span
                        v-if="clusterPayload(signal).device_model || clusterPayload(signal).channel_label"
                        class="text-secondary"
                      >
                        <template v-if="clusterPayload(signal).device_model">
                          &middot; {{ clusterPayload(signal).device_model }}
                        </template>
                        <template v-if="clusterPayload(signal).channel_label">
                          &middot; {{ $t('docs-gaps-cluster-via', { channel: clusterPayload(signal).channel_label ?? '' }) }}
                        </template>
                      </span>
                    </p>
                    <ul class="mt-1.5 flex flex-col gap-0.5">
                      <li
                        v-for="(title, idx) in clusterPayload(signal).sample_titles ?? []"
                        :key="idx"
                        class="text-xs text-secondary truncate"
                      >
                        <RouterLink
                          v-if="clusterPayload(signal).ticket_ids?.[idx]"
                          :to="ticketPathForId(clusterPayload(signal).ticket_ids![idx])"
                          class="hover:text-accent transition-colors"
                        >
                          <span v-if="numberForTicketId(clusterPayload(signal).ticket_ids![idx]) !== undefined" class="text-tertiary">#{{ numberForTicketId(clusterPayload(signal).ticket_ids![idx]) }}</span>
                          {{ title }}
                        </RouterLink>
                      </li>
                    </ul>
                    <p
                      v-if="(clusterPayload(signal).member_count ?? 0) > (clusterPayload(signal).sample_titles?.length ?? 0)"
                      class="text-2xs text-tertiary mt-1"
                    >
                      &hellip; {{ $t('docs-gaps-cluster-more', { count: (clusterPayload(signal).member_count ?? 0) - (clusterPayload(signal).sample_titles?.length ?? 0) }) }}
                    </p>
                  </template>

                  <!-- Stale-doc signal: a verified-but-now-stale
                       page that 'resolves' recently-closed tickets.
                       Editorial action is to re-verify or update
                       the doc, which auto-dismisses the gap. -->
                  <template v-else-if="signal.signal_type === 'stale_doc'">
                    <RouterLink
                      v-if="stalePage(signal)"
                      :to="`/documentation/${stalePage(signal)!.slug}`"
                      class="text-sm text-primary hover:text-accent transition-colors"
                    >
                      📄 {{ stalePage(signal)!.title || $t('docs-gaps-stale-untitled') }}
                    </RouterLink>
                    <p class="text-2xs text-tertiary mt-1">
                      <template v-if="staleDocPayload(signal).verified_at">
                        <span class="text-secondary">
                          {{ $t('docs-gaps-stale-verified', { time: formatRelativeTime(staleDocPayload(signal).verified_at!) }) }}
                        </span>
                      </template>
                      <template v-else>
                        {{ $t('docs-gaps-stale-verified-no-time') }}
                      </template>
                      <template v-if="(staleDocPayload(signal).days_stale ?? 0) > 0">
                        &middot;
                        <span class="text-status-warning font-medium">
                          {{ $t('docs-gaps-stale-days-past-due', { count: staleDocPayload(signal).days_stale ?? 0 }) }}
                        </span>
                      </template>
                    </p>
                    <p
                      v-if="(staleDocPayload(signal).recent_ticket_ids?.length ?? 0) > 0"
                      class="text-2xs text-tertiary mt-1"
                    >
                      <span class="text-secondary">{{ staleDocPayload(signal).recent_ticket_ids!.length }}</span>
                      {{ $t('docs-gaps-stale-recent-tickets', { count: staleDocPayload(signal).recent_ticket_ids!.length }) }}
                      <span class="text-tertiary">
                        <template v-for="(tid, i) in staleDocPayload(signal).recent_ticket_ids!.slice(0, 5)" :key="tid">
                          <RouterLink
                            :to="ticketPath({ id: tid, number: numberForTicketId(tid) })"
                            class="hover:text-accent transition-colors"
                          >#{{ numberForTicketId(tid) ?? '' }}</RouterLink><span v-if="i < Math.min(4, staleDocPayload(signal).recent_ticket_ids!.length - 1)">, </span>
                        </template>
                        <template v-if="(staleDocPayload(signal).recent_ticket_ids?.length ?? 0) > 5">
                          {{ $t('docs-gaps-stale-plus-more', { count: staleDocPayload(signal).recent_ticket_ids!.length - 5 }) }}
                        </template>
                      </span>
                    </p>
                    <p class="text-2xs text-tertiary mt-1 italic">
                      {{ $t('docs-gaps-stale-auto-dismiss') }}
                    </p>
                  </template>

                  <!-- Failed-search signal: a recurring zero-result
                       query. Shows the query text, occurrence
                       count, and first/last seen times. -->
                  <template v-else-if="signal.signal_type === 'failed_search'">
                    <p class="text-sm text-primary">
                      "{{ failedSearchPayload(signal).query_sample ?? signal.source_ref }}"
                    </p>
                    <p class="text-2xs text-tertiary mt-1">
                      {{ $t('docs-gaps-failed-search-count', { count: failedSearchPayload(signal).count ?? 0 }) }}
                      <template v-if="failedSearchPayload(signal).people !== undefined">
                        &middot; {{ $t('docs-gaps-failed-search-people', { count: failedSearchPayload(signal).people ?? 0 }) }}
                      </template>
                      <template v-if="failedSearchPayload(signal).first_seen && failedSearchPayload(signal).last_seen">
                        &middot; {{ $t('docs-gaps-failed-search-range', { first: formatRelativeTime(failedSearchPayload(signal).first_seen!), last: formatRelativeTime(failedSearchPayload(signal).last_seen!) }) }}
                      </template>
                    </p>
                  </template>

                  <!-- Manual flag (and other ticket-typed signals):
                       single ticket as the source. -->
                  <template v-else-if="signal.source_kind === 'ticket'">
                    <RouterLink
                      :to="ticketPath({ id: Number(signal.source_ref), number: numberForTicketId(Number(signal.source_ref)) })"
                      class="text-sm text-primary hover:text-accent transition-colors"
                    >
                      <template v-if="numberForTicketId(Number(signal.source_ref)) !== undefined">#{{ numberForTicketId(Number(signal.source_ref)) }}</template>
                      <span v-if="signal.ticket_title" class="text-secondary">
                        &middot; {{ signal.ticket_title }}
                      </span>
                    </RouterLink>
                  </template>

                  <p v-else class="text-sm text-secondary">
                    {{ signal.source_ref }}
                  </p>

                  <!-- Detector attribution: who flagged it
                       (manual_flag) or which auto-detector emitted
                       it. Renders below the source so it reads as
                       provenance, not as the headline. -->
                  <p
                    v-if="signal.detected_by_user"
                    class="text-2xs text-tertiary mt-1"
                  >
                    {{ $t('docs-gaps-flagged-by', { name: personName(signal.detected_by_user) }) }}
                  </p>
                  <p
                    v-if="signal.payload?.reason"
                    class="text-xs text-tertiary mt-1 italic"
                  >
                    "{{ signal.payload.reason }}"
                  </p>
                </div>
              </li>
            </ul>
            <p v-else class="text-sm text-tertiary">{{ $t('docs-gaps-evidence-empty') }}</p>
          </section>

          <!-- Resolve: write the doc (a draft tied to the gap, resolved when it
               is published), or pick a page that already answers it. Either
               way the page is linked to every ticket the gap cites. -->
          <section
            v-if="selectedGap.status === 'open' || selectedGap.status === 'drafting'"
            class="rounded-lg border border-default p-4 flex flex-col gap-4"
          >
            <div class="flex flex-col gap-1">
              <p class="text-sm font-medium text-primary">{{ $t('docs-gaps-resolve-heading') }}</p>
              <p class="text-sm text-secondary">{{ $t('docs-gaps-resolve-body') }}</p>
            </div>

            <div v-if="selectedGap.status === 'drafting' && draftPage" class="flex flex-col gap-1">
              <RouterLink
                :to="`/documentation/${draftPage.slug}`"
                class="text-sm text-accent hover:underline w-fit"
              >
                {{ $t('docs-gaps-draft-link', { title: draftPage.title }) }}
              </RouterLink>
              <p class="text-xs text-tertiary">{{ $t('docs-gaps-draft-note') }}</p>
            </div>
            <div v-else>
              <Button :loading="writeMutation.asyncStatus.value === 'loading'" @click="writeDoc">
                {{ $t('docs-gaps-write-doc') }}
              </Button>
            </div>

            <div class="flex flex-col gap-2 border-t border-default pt-4">
              <span class="text-xs text-tertiary">{{ $t('docs-gaps-resolve-existing') }}</span>
              <div class="flex flex-col sm:flex-row gap-2 sm:items-center">
                <SearchableDropdown
                  v-model="resolvePageId"
                  :options="resolvePageOptions"
                  :placeholder="$t('docs-gaps-resolve-pick')"
                  :empty-message="$t('docs-gaps-resolve-no-pages')"
                  class="flex-1 min-w-0"
                />
                <Button
                  variant="secondary"
                  :disabled="!resolvePageId"
                  :loading="resolveMutation.asyncStatus.value === 'loading'"
                  @click="resolveWithPage"
                >
                  {{ $t('docs-gaps-resolve-button') }}
                </Button>
              </div>
            </div>
          </section>
        </article>
    </section>
  </div>
</template>
