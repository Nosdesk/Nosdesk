<!--
What happened at a place: assets arriving, leaving and moving inside it,
the work recorded on them here, the tickets placed here, and changes to the
place itself. Newest first, a page at a time.

The first page is a Pinia Colada query, so the timeline paints from cache
on a return visit; "Show older" appends pages by cursor. The rows sit on
the asset timeline's grid (date, a gutter, text), so an asset's page and a
site's read as one system.
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import type { PlaceTimelineEntry, PlaceTimelinePage } from '@nosdesk/core/types/places'
import { formatDay } from '@/components/assets/assetTimeline'
import { timelineLine, TIMELINE_FILTERS } from './timelineWords'
import type { Translate } from './placesModel'
import { TEXT_ACTION } from './styles'

const props = defineProps<{
  siteId: number
  /** Narrowed to a location and the ones inside it. */
  locationId?: number | null
  siteName: string
}>()

const { $t } = useFluent()
const t = $t as Translate

const filter = ref('all')
const sources = computed(() => TIMELINE_FILTERS.find((f) => f.id === filter.value)?.sources)
const params = computed(() => (sources.value ? { sources: sources.value } : {}))

function load(before?: string): Promise<PlaceTimelinePage> {
  const p = { ...params.value, before }
  return props.locationId != null
    ? placesService.locationTimeline(props.locationId, p)
    : placesService.siteTimeline(props.siteId, p)
}

const first = useWorkspaceQuery({
  key: () =>
    props.locationId != null
      ? placesKeys.locationTimeline(props.locationId, params.value)
      : placesKeys.siteTimeline(props.siteId, params.value),
  query: () => load(),
})

const older = ref<PlaceTimelineEntry[]>([])
const olderCursor = ref<string | null | undefined>(undefined)
const loadingOlder = ref(false)
// A new place or filter, or a refreshed first page, starts the list again.
watch(
  () => first.data.value,
  () => {
    older.value = []
    olderCursor.value = undefined
  },
)

const entries = computed(() => [...(first.data.value?.entries ?? []), ...older.value])
const nextCursor = computed(() => (olderCursor.value !== undefined ? olderCursor.value : (first.data.value?.next_cursor ?? null)))
const lines = computed(() =>
  entries.value.map((entry) => ({ entry, line: timelineLine(entry, t, props.siteName), date: formatDay(entry.day, 'monthDay'), full: formatDay(entry.day) })),
)
const loaded = computed(() => first.data.value !== undefined)

async function showOlder(): Promise<void> {
  const cursor = nextCursor.value
  if (!cursor || loadingOlder.value) return
  loadingOlder.value = true
  try {
    const page = await load(cursor)
    older.value = [...older.value, ...page.entries]
    olderCursor.value = page.next_cursor
  } finally {
    loadingOlder.value = false
  }
}
</script>

<template>
  <section class="flex flex-col gap-2" aria-labelledby="place-timeline-title" data-testid="place-timeline">
    <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
      <h2 id="place-timeline-title" class="text-sm font-semibold text-primary">{{ $t('places-timeline') }}</h2>
      <div class="-mx-4 flex gap-1 overflow-x-auto px-4 sm:mx-0 sm:px-0" role="group" :aria-label="$t('places-timeline-filter')">
        <button
          v-for="f in TIMELINE_FILTERS"
          :key="f.id"
          type="button"
          class="shrink-0 rounded-full px-2.5 py-1 text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent pointer-coarse:px-3 pointer-coarse:py-1.5 pointer-coarse:text-sm"
          :class="filter === f.id ? 'bg-surface-hover font-medium text-primary' : 'text-secondary hover:bg-surface-alt hover:text-primary'"
          :aria-pressed="filter === f.id"
          @click="filter = f.id"
        >{{ $t(`places-timeline-filter-${f.id}`) }}</button>
      </div>
    </div>

    <div class="rounded-lg border border-default bg-surface">
      <ul v-if="lines.length" class="flex flex-col py-1.5">
        <li v-for="{ entry, line, date, full } in lines" :key="entry.key" class="place-timeline-grid py-1.5">
          <time class="whitespace-nowrap text-xs leading-5 tabular-nums text-tertiary" :title="full">{{ date }}</time>
          <p class="min-w-0 text-sm leading-5 [overflow-wrap:anywhere]" :class="line.strong ? 'font-medium text-primary' : 'text-secondary'">
            <RouterLink v-if="line.to" :to="line.to" class="hover:text-primary hover:underline">
              <template v-if="line.number != null"><span class="tabular-nums">#{{ line.number }}</span>&nbsp;</template>{{ line.text }}
            </RouterLink>
            <template v-else>{{ line.text }}</template>
          </p>
          <p v-if="line.facts.length" class="place-timeline-facts min-w-0 text-xs leading-5 text-secondary [overflow-wrap:anywhere]">
            <template v-for="(fact, i) in line.facts" :key="fact.key">
              <span v-if="i > 0" class="text-tertiary" aria-hidden="true"> · </span>
              <RouterLink v-if="fact.to" :to="fact.to" class="underline decoration-strong underline-offset-2 hover:text-primary">{{ fact.text }}</RouterLink>
              <span v-else>{{ fact.text }}</span>
            </template>
          </p>
        </li>
      </ul>
      <p v-else-if="loaded" class="px-3 py-3 text-sm text-secondary">{{ $t('places-timeline-empty') }}</p>
      <div v-if="nextCursor" class="border-t border-default px-3 py-2 text-sm">
        <button type="button" :class="TEXT_ACTION" :disabled="loadingOlder" data-testid="place-timeline-older" @click="showOlder">
          {{ $t('places-timeline-older') }}
        </button>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* The asset timeline's lines: the date at the left edge, then the text.
   A place's rows carry no state mark, so the gutter is the column gap. */
.place-timeline-grid {
  display: grid;
  grid-template-columns: 3.25rem minmax(0, 1fr);
  column-gap: 0.75rem;
  padding-inline: 0.75rem;
}
.place-timeline-facts {
  grid-column: 2;
}
</style>
