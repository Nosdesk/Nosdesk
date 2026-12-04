<!--
Development only. Frame 4: Places on desktop (02-experience.md 5.1).

Three columns: the nav, a 360 px list pane that scrolls on its own, and the
map in the rest. The list and the map are one browser: a row and its pin
select and highlight each other, and the accent on the map means selected
and nothing else. A segment is drawn only when it has rows, so a sole
trader sees Jobs with no control above it.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import type { MapPin } from '@/components/location/types'
import DesktopShell from '../chrome/DesktopShell.vue'
import MapBox from '../chrome/MapBox.vue'
import SiteSummary from '../chrome/SiteSummary.vue'
import TreeList, { type TreeRow } from '../chrome/TreeList.vue'
import { DENSE_PINS, HEAD_OFFICE, BROADCAST_SITES, JOBS, MSP_CLIENTS, ORG_SITES } from '../fixtures'
import { clientRows, jobRow, pinsOf, siteRow } from '../placeRows'

const props = defineProps<{ state: string }>()

const WORKSPACES: Record<string, string> = {
  sole: 'Harbour Plumbing',
  org: 'Harbour Dental',
  msp: 'Kelpie IT',
  dense: 'Kelpie IT',
}
const workspace = computed(() => WORKSPACES[props.state] ?? 'Lakeside Broadcast')

const selected = ref<string | null>(props.state === 'selected' ? HEAD_OFFICE.id : null)
const highlighted = ref<string | null>(null)
const segment = ref<'sites' | 'jobs'>('sites')
const onlyOnMap = ref(false)

const placedJobs = JOBS.filter((j) => j.pin)
const days = (['Today', 'Tomorrow', 'Later'] as const).map((day) => ({ day, rows: placedJobs.filter((j) => j.day === day).map(jobRow) }))

const rows = computed<TreeRow[]>(() => {
  switch (props.state) {
    case 'org':
      return ORG_SITES.map((s) => siteRow(s))
    case 'msp':
      return clientRows(MSP_CLIENTS, ['acme'])
    case 'dense':
      return DENSE_PINS.map((p) => ({ id: p.id, level: 0, name: p.label, sub: 'Melbourne' }))
    default:
      return BROADCAST_SITES.map((s) => siteRow(s))
  }
})

const pins = computed<MapPin[]>(() => {
  switch (props.state) {
    case 'sole':
      return placedJobs.map((j) => j.pin!)
    case 'org':
      return pinsOf(ORG_SITES)
    case 'msp':
      return pinsOf(MSP_CLIENTS.flatMap((c) => c.sites))
    case 'dense':
      return DENSE_PINS
    default:
      return pinsOf(BROADCAST_SITES)
  }
})
</script>

<template>
  <DesktopShell active="places" :workspace="workspace">
    <div class="flex min-h-0 flex-1">
      <section class="flex shrink-0 flex-col border-r border-default bg-surface" :style="{ width: '360px' }" aria-label="Places">
        <template v-if="selected && state === 'selected'">
          <button type="button" class="flex h-11 shrink-0 items-center gap-1 border-b border-default px-3 text-sm text-secondary hover:text-primary" @click="selected = null">
            <Icon name="chevronLeft" size="xs" /> Places
          </button>
          <div class="min-h-0 flex-1 overflow-y-auto p-4">
            <SiteSummary :site="HEAD_OFFICE" />
          </div>
        </template>

        <template v-else>
          <div class="flex shrink-0 flex-col gap-3 p-4 pb-3">
            <div class="flex items-center justify-between gap-2">
              <h1 class="text-base font-semibold">Places</h1>
              <Button size="sm" variant="secondary" icon="add">Add</Button>
            </div>
            <FormInput model-value="" placeholder="Find a place or address" size="sm" aria-label="Find a place or address" />
            <SegmentedControl
              v-if="state !== 'sole'"
              v-model="segment"
              :options="[{ value: 'sites', label: 'Sites' }, { value: 'jobs', label: 'Jobs' }]"
              aria-label="Show"
              size="sm"
              class="self-start"
            />
          </div>

          <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-3 pb-3">
            <template v-if="state === 'sole'">
              <section v-for="d in days" :key="d.day" class="flex flex-col gap-0.5" :aria-label="d.day">
                <h2 class="px-1 text-xs font-medium text-secondary">{{ d.day }}</h2>
                <TreeList :rows="d.rows" :selected="selected" :highlighted="highlighted" @select="selected = $event" @hover="highlighted = $event" />
              </section>
            </template>
            <TreeList v-else :rows="rows" :selected="selected" :highlighted="highlighted" @select="selected = $event" @hover="highlighted = $event" />
          </div>

          <div v-if="state === 'sole'" class="flex shrink-0 items-center border-t border-default px-4 py-2.5">
            <ToggleSwitch v-model="onlyOnMap" label="Show only what’s on the map" size="sm" />
          </div>
        </template>
      </section>

      <div v-if="state === 'dense'" class="flex min-w-0 flex-1">
        <figure v-for="(c, i) in [true, false]" :key="i" class="flex min-w-0 flex-1 flex-col" :class="i ? 'border-l border-default' : ''">
          <figcaption class="flex h-11 shrink-0 flex-col justify-center border-b border-default bg-surface px-4">
            <span class="text-sm font-medium">{{ c ? 'A. A circle with a count' : 'B. No cluster mark' }}</span>
            <span class="text-xs text-secondary">{{ c ? 'Decision E17. Splits as you zoom in.' : 'The same twelve sites, each pin drawn where it falls.' }}</span>
          </figcaption>
          <div class="min-h-0 flex-1">
            <MapBox v-model:selected="selected" v-model:highlighted="highlighted" :pins="pins" :cluster="c" selectable :cooperative="false" :zoom="13" :center="{ lat: -37.8105, lon: 144.965 }" label="Sites" />
          </div>
        </figure>
      </div>
      <div v-else class="min-w-0 flex-1">
        <MapBox v-model:selected="selected" v-model:highlighted="highlighted" :pins="pins" selectable :cooperative="false" :label="state === 'sole' ? 'Open jobs' : 'Sites'" />
      </div>
    </div>
  </DesktopShell>
</template>
