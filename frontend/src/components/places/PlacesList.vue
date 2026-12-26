<!--
The list side of Places: Find, the Sites and Jobs segments, and the rows.

A segment is drawn only when it has rows, and the control only when both
do: a sole trader with jobs and no sites sees his jobs with nothing above
them, and nobody is asked which kind of workspace this is. Find filters the
names already here as you type. The archived filter and the map filter sit
at the foot, where a quiet control belongs; neither gets a row of its own
unless it has something to offer. Until the workspace has a client, the
foot also holds the one way in to make the first, so no other client
control shows before there is one.

While assets carry typed locations that no place holds yet, the list says
so: in the empty state, as the way in that fits an upgraded workspace,
and otherwise as one quiet line at the foot, in either segment. Once
nothing is left to sort, neither shows. Homes that don't say who lives there
are counted at the foot of Sites the same way; choosing the count lists only
them.
-->
<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import PlaceTree from './PlaceTree.vue'
import type { JobDay, PlaceTreeRow } from './placesModel'
import { TEXT_ACTION } from './styles'

export type PlacesSegment = 'sites' | 'jobs'

const props = defineProps<{
  siteRows: PlaceTreeRow[]
  jobGroups: { day: JobDay; rows: PlaceTreeRow[] }[]
  /** Whether each segment has anything at all, before Find narrows it. */
  hasSites: boolean
  hasJobs: boolean
  selected?: string | null
  highlighted?: string | null
  touch?: boolean
  canEdit?: boolean
  /** Archived sites, counted; the filter shows only when there are some. */
  archivedCount: number
  /** The map is on, so jobs can be narrowed to what it shows. */
  mapOn?: boolean
  /** Only Find and the count line: the phone sheet at its lowest. */
  peek?: boolean
  /** The count line under Find at peek. */
  summary?: string
  /** Offer "Add a client" at the foot: staff, and no client yet. */
  clientsLink?: boolean
  /** Typed locations waiting for a place, for staff: how many strings, and
   *  how many assets carry them. Null or none to sort says nothing. */
  typed?: { names: number; assets: number } | null
  /** Homes that don't say who lives there, counted, for staff. */
  homesToName?: number
}>()

const query = defineModel<string>('query', { required: true })
const segment = defineModel<PlacesSegment>('segment', { required: true })
const showArchived = defineModel<boolean>('showArchived', { required: true })
const onlyOnMap = defineModel<boolean>('onlyOnMap', { required: true })
/** Only the homes that don't say who lives there. */
const onlyHomes = defineModel<boolean>('onlyHomes', { default: false })

const emit = defineEmits<{
  select: [id: string]
  toggle: [id: string]
  hover: [id: string | null]
  add: []
  /** Sort the typed locations into places. */
  sort: []
  /** Find took focus: a phone sheet rises to make room for the keyboard. */
  'find-focus': []
}>()

const findWrap = ref<HTMLElement | null>(null)

const empty = computed(() => !props.hasSites && !props.hasJobs)
const toSort = computed(() => (props.typed && props.typed.names > 0 ? props.typed : null))
const both = computed(() => props.hasSites && props.hasJobs)
/** The segment on screen: the chosen one, or the only one with rows. */
const shown = computed<PlacesSegment>(() => (both.value ? segment.value : props.hasJobs ? 'jobs' : 'sites'))
const noMatch = computed(
  () =>
    query.value.trim() !== '' &&
    (shown.value === 'sites' ? props.siteRows.length === 0 : props.jobGroups.length === 0),
)

/** `/` goes to Find, unless something is already being typed into. */
function onSlash(event: KeyboardEvent): void {
  if (event.key !== '/' || event.metaKey || event.ctrlKey || event.altKey) return
  const target = event.target as HTMLElement | null
  if (target && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName))) return
  const input = findWrap.value?.querySelector('input')
  if (!input) return
  event.preventDefault()
  input.focus()
}
onMounted(() => window.addEventListener('keydown', onSlash))
onBeforeUnmount(() => window.removeEventListener('keydown', onSlash))
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col" data-testid="places-list">
    <!-- Nothing placed yet: one line and one action, no illustration. -->
    <div v-if="empty" class="flex flex-col items-start gap-3 p-4" data-testid="places-empty">
      <!-- An upgraded workspace: its assets already say where they are. -->
      <template v-if="toSort">
        <p class="max-w-prose text-secondary" :class="touch ? 'text-base' : 'text-sm'" data-testid="places-empty-typed">
          {{ $t('places-empty-typed', { assets: toSort.assets, names: toSort.names }) }}
        </p>
        <div class="flex flex-wrap items-center gap-2">
          <Button variant="secondary" size="sm" data-testid="places-sort-typed" @click="emit('sort')">{{ $t('places-typed-sort') }}</Button>
          <Button v-if="canEdit" variant="ghost" size="sm" icon="add" @click="emit('add')">{{ $t('places-add-place') }}</Button>
        </div>
      </template>
      <template v-else>
        <p class="max-w-prose text-secondary" :class="touch ? 'text-base' : 'text-sm'">{{ $t('places-empty') }}</p>
        <Button v-if="canEdit" variant="secondary" size="sm" icon="add" @click="emit('add')">{{ $t('places-add-place') }}</Button>
      </template>
    </div>

    <template v-else>
      <div ref="findWrap" class="flex shrink-0 flex-col gap-3" :class="touch ? 'px-4 pb-2' : 'p-4 pb-3'">
        <FormInput
          v-model="query"
          type="search"
          size="sm"
          :placeholder="$t('places-find')"
          :aria-label="$t('places-find')"
          @focus="emit('find-focus')"
        />
        <p v-if="peek && summary" class="text-sm text-secondary">{{ summary }}</p>
        <SegmentedControl
          v-if="both && !peek"
          v-model="segment"
          :options="[
            { value: 'sites', label: $t('places-segment-sites') },
            { value: 'jobs', label: $t('places-segment-jobs') },
          ]"
          :aria-label="$t('places-segment-label')"
          size="sm"
          class="self-start"
        />
      </div>

      <template v-if="!peek">
        <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto overscroll-contain pb-3" :class="touch ? 'px-3' : 'px-3'">
          <p v-if="noMatch" class="px-1 text-secondary" :class="touch ? 'text-base' : 'text-sm'" data-testid="places-no-match">
            {{ $t('places-find-none', { query: query.trim() }) }}
          </p>

          <PlaceTree
            v-else-if="shown === 'sites'"
            :rows="siteRows"
            :selected="selected"
            :highlighted="highlighted"
            :touch="touch"
            :label="$t('places-segment-sites')"
            @select="emit('select', $event)"
            @toggle="emit('toggle', $event)"
            @hover="emit('hover', $event)"
          />

          <template v-else>
            <section v-for="group in jobGroups" :key="group.day" class="flex flex-col gap-0.5" :aria-label="$t(`places-jobs-${group.day}`)">
              <h2 class="px-1 font-medium text-secondary" :class="touch ? 'text-sm' : 'text-xs'">{{ $t(`places-jobs-${group.day}`) }}</h2>
              <PlaceTree
                :rows="group.rows"
                :selected="selected"
                :highlighted="highlighted"
                :touch="touch"
                :label="$t(`places-jobs-${group.day}`)"
                @select="emit('select', $event)"
                @hover="emit('hover', $event)"
              />
            </section>
          </template>
        </div>

        <!-- The foot: one quiet filter for the segment on screen, and what
             is left to sort. -->
        <div
          v-if="(shown === 'jobs' && mapOn) || (shown === 'sites' && (archivedCount > 0 || clientsLink || homesToName)) || toSort"
          class="flex shrink-0 flex-wrap items-center gap-x-5 gap-y-2 border-t border-default px-4 py-2.5"
          :class="touch ? 'text-base' : 'text-sm'"
          data-testid="places-foot"
        >
          <ToggleSwitch v-if="shown === 'jobs' && mapOn" v-model="onlyOnMap" :label="$t('places-only-on-map')" size="sm" />
          <button v-if="shown === 'sites' && archivedCount > 0" type="button" :class="TEXT_ACTION" :aria-pressed="showArchived" data-testid="places-archived-toggle" @click="showArchived = !showArchived">
            {{ showArchived ? $t('places-hide-archived') : $t('places-show-archived', { count: archivedCount }) }}
          </button>
          <button v-if="shown === 'sites' && homesToName" type="button" :class="TEXT_ACTION" :aria-pressed="onlyHomes" data-testid="places-homes-toggle" @click="onlyHomes = !onlyHomes">
            {{ onlyHomes ? $t('places-homes-all') : $t('places-homes-foot', { count: homesToName }) }}
          </button>
          <button v-if="toSort" type="button" :class="TEXT_ACTION" data-testid="places-sort-typed" @click="emit('sort')">
            {{ $t('places-typed-foot', { count: toSort.names }) }}
          </button>
          <RouterLink v-if="shown === 'sites' && clientsLink" :to="{ path: '/clients', query: { add: '1' } }" class="ml-auto" :class="TEXT_ACTION" data-testid="places-add-client">
            {{ $t('places-add-client') }}
          </RouterLink>
        </div>
      </template>
    </template>
  </div>
</template>
