<!--
Development only: one frame as its own document. The index embeds these in
iframes; a phone or a screenshot opens one directly.
-->
<script setup lang="ts">
import { computed, type Component } from 'vue'
import { ConfigProvider, TooltipProvider } from 'reka-ui'
import { FRAMES, surface } from './surface'
import DayPhone from './frames/DayPhone.vue'
import JobPhone from './frames/JobPhone.vue'
import PickerFrame from './frames/PickerFrame.vue'
import PlacesDesktop from './frames/PlacesDesktop.vue'
import PlacesPhone from './frames/PlacesPhone.vue'
import SitePage from './frames/SitePage.vue'
import StandIn from './frames/StandIn.vue'

const frames: Record<string, Component> = {
  job: JobPhone,
  day: DayPhone,
  picker: PickerFrame,
  places: PlacesDesktop,
  'places-phone': PlacesPhone,
  site: SitePage,
  standin: StandIn,
}

const def = computed(() => FRAMES.find((f) => f.id === surface.frame))
const state = computed(() => {
  const states = def.value?.states ?? []
  return states.find((s) => s.id === surface.state)?.id ?? states[0]?.id ?? ''
})
const frame = computed(() => (surface.frame ? frames[surface.frame] : undefined))
</script>

<template>
  <ConfigProvider teleport-to="#overlays">
    <TooltipProvider :delay-duration="300">
      <component :is="frame" v-if="frame" :state="state" :form="surface.form" />
      <p v-else class="p-4 text-sm text-secondary">No frame called "{{ surface.frame }}".</p>
    </TooltipProvider>
  </ConfigProvider>
</template>
