<!--
Development only: a selected site's summary, in the Places pane on desktop
and the half-height sheet on a phone. The page's reading order in small:
where it is, how to get in, what is here now, what is inside.
-->
<script setup lang="ts">
import Button from '@/components/common/Button.vue'
import TextAction from './TextAction.vue'
import TreeList from './TreeList.vue'
import type { Site } from '../fixtures'
import { insideRows } from '../placeRows'

defineProps<{ site: Site; phone?: boolean }>()
</script>

<template>
  <div class="flex flex-col" :class="phone ? 'gap-3' : 'gap-4'">
    <div class="flex flex-col gap-0.5">
      <h2 class="font-semibold" :class="phone ? 'text-lg' : 'text-base'">{{ site.name }}</h2>
      <p class="text-secondary" :class="phone ? 'text-base' : 'text-sm'">{{ site.address }}</p>
    </div>
    <div class="flex items-center gap-5" :class="phone ? 'text-base' : 'text-sm'">
      <Button v-if="phone">Open in Maps</Button>
      <TextAction v-else>Open in Maps</TextAction>
      <TextAction>Open page</TextAction>
    </div>
    <p v-if="site.notes" :class="phone ? 'text-base' : 'text-sm'">{{ site.notes }}</p>
    <div class="flex flex-col gap-1">
      <h3 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">Here now</h3>
      <p v-if="phone" class="text-base">{{ site.counts }}</p>
      <ul v-else class="flex flex-col gap-0.5 text-sm">
        <li v-for="c in site.counts.split(' · ')" :key="c"><a href="#" class="hover:underline" @click.prevent>{{ c }}</a></li>
      </ul>
    </div>
    <div v-if="site.inside && !phone" class="flex flex-col gap-1">
      <h3 class="text-xs font-medium text-secondary">Inside</h3>
      <TreeList :rows="insideRows(site.inside)" class="-mx-1" />
    </div>
  </div>
</template>
