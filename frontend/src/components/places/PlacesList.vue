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
}>()

const query = defineModel<string>('query', { required: true })
const segment = defineModel<PlacesSegment>('segment', { required: true })
const showArchived = defineModel<boolean>('showArchived', { required: true })
const onlyOnMap = defineModel<boolean>('onlyOnMap', { required: true })

const emit = defineEmits<{
  select: [id: string]
  toggle: [id: string]
  hover: [id: string | null]
  add: []
  /** Find took focus: a phone sheet rises to make room for the keyboard. */
  'find-focus': []
}>()

const findWrap = ref<HTMLElement | null>(null)

const empty = computed(() => !props.hasSites && !props.hasJobs)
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
      <p class="max-w-prose text-secondary" :class="touch ? 'text-base' : 'text-sm'">{{ $t('places-empty') }}</p>
      <Button v-if="canEdit" variant="secondary" size="sm" icon="add" @click="emit('add')">{{ $t('places-add-place') }}</Button>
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

        <!-- The foot: one quiet filter for the segment on screen. -->
        <div
          v-if="shown === 'jobs' && mapOn"
          class="flex shrink-0 items-center border-t border-default px-4 py-2.5"
        >
          <ToggleSwitch v-model="onlyOnMap" :label="$t('places-only-on-map')" size="sm" />
        </div>
        <div
          v-else-if="shown === 'sites' && (archivedCount > 0 || clientsLink)"
          class="flex shrink-0 flex-wrap items-center gap-x-5 gap-y-2 border-t border-default px-4 py-2.5"
          :class="touch ? 'text-base' : 'text-sm'"
        >
          <button v-if="archivedCount > 0" type="button" :class="TEXT_ACTION" :aria-pressed="showArchived" data-testid="places-archived-toggle" @click="showArchived = !showArchived">
            {{ showArchived ? $t('places-hide-archived') : $t('places-show-archived', { count: archivedCount }) }}
          </button>
          <RouterLink v-if="clientsLink" :to="{ path: '/clients', query: { add: '1' } }" class="ml-auto" :class="TEXT_ACTION" data-testid="places-add-client">
            {{ $t('places-add-client') }}
          </RouterLink>
        </div>
      </template>
    </template>
  </div>
</template>
