<!--
Development only. Frame 5: Places on a phone (02-experience.md 5.2).

A full map with a sheet at three heights. Peek: Find and a one-line count.
Half: the selected site's summary, with the page's one filled button.
Full: the same tree as desktop. The map's credit rides above the sheet.

The map's box ends just under the sheet's top edge, so the map fits and
centres its pins in the part a person can see, at every sheet height.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import FormInput from '@/components/common/FormInput.vue'
import IconButton from '@/components/common/IconButton.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import MapBox from '../chrome/MapBox.vue'
import PhoneShell from '../chrome/PhoneShell.vue'
import SiteSummary from '../chrome/SiteSummary.vue'
import TreeList from '../chrome/TreeList.vue'
import { HEAD_OFFICE, BROADCAST_SITES } from '../fixtures'
import { pinsOf, siteRow } from '../placeRows'

const props = defineProps<{ state: string }>()

const selected = ref<string | null>(props.state === 'half' ? HEAD_OFFICE.id : null)
const segment = ref<'sites' | 'jobs'>('sites')
const pins = pinsOf(BROADCAST_SITES)
const rows = BROADCAST_SITES.map((s) => siteRow(s))
/** The sheet's height as a share of the space under the app bar. */
const height = computed(() => (props.state === 'full' ? '88%' : props.state === 'half' ? '56%' : 'auto'))
</script>

<template>
  <PhoneShell nav="more">
    <template #title>
      <h1 class="text-base font-semibold">Places</h1>
    </template>
    <template #trailing>
      <IconButton label="Add a place" icon="add" variant="ghost" :tooltip="false" />
    </template>

    <div class="min-h-0 flex-1">
      <MapBox v-model:selected="selected" :pins="pins" selectable :cooperative="false" :inset-bottom="16" label="Sites" />
    </div>

    <section class="relative z-10 -mt-4 flex shrink-0 flex-col rounded-t-2xl border-t border-default bg-surface" :style="{ height }" aria-label="Places">
      <!-- The grab area: the top 44 px only, so the list never moves the map. -->
      <div class="flex h-6 shrink-0 items-center justify-center"><span class="h-1 w-9 rounded-full bg-surface-hover" aria-hidden="true" /></div>

      <div v-if="state === 'half'" class="min-h-0 flex-1 overflow-y-auto px-4 pb-4">
        <SiteSummary :site="HEAD_OFFICE" phone />
      </div>

      <div v-else class="flex min-h-0 flex-1 flex-col gap-2 px-4 pb-3">
        <FormInput model-value="" placeholder="Find a place or address" size="sm" aria-label="Find a place or address" />
        <p v-if="state === 'peek'" class="text-sm text-secondary">4 sites · 2 jobs today</p>
        <template v-else>
          <SegmentedControl v-model="segment" :options="[{ value: 'sites', label: 'Sites' }, { value: 'jobs', label: 'Jobs' }]" aria-label="Show" class="self-start" />
          <div class="-mx-1 min-h-0 flex-1 overflow-y-auto">
            <TreeList :rows="rows" :selected="selected" touch />
          </div>
        </template>
      </div>
    </section>
  </PhoneShell>
</template>
