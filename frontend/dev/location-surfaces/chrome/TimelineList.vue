<!--
Development only: timeline rows on the asset timeline's grid (date, a
gutter one mark wide, text), so an asset's and a site's read as one system.
The gutter holds one kind of mark, a move between lifecycle states, as in
AssetTimelineEntry. Rows name places and never print a street address.
-->
<script setup lang="ts">
import Icon from '@/components/common/Icon.vue'
import type { TimelineRow } from '../fixtures'

defineProps<{ rows: TimelineRow[] }>()
</script>

<template>
  <ul class="flex flex-col py-1.5">
    <li v-for="(r, i) in rows" :key="i" class="surf-timeline py-1.5">
      <time class="whitespace-nowrap text-xs leading-5 tabular-nums text-tertiary">{{ r.date }}</time>
      <span v-if="r.moved" class="flex h-5 items-center text-secondary" role="img" aria-label="Status changed">
        <span class="flex h-3.5 w-3.5"><Icon name="circleDot" class="h-full w-full" /></span>
      </span>
      <span v-else aria-hidden="true" />
      <p class="min-w-0 text-sm leading-5" :class="r.moved ? 'text-secondary' : 'font-medium text-primary'">{{ r.text }}</p>
      <p v-if="r.facts.length" class="surf-timeline-facts min-w-0 text-xs leading-5 text-secondary">
        <template v-for="(f, j) in r.facts" :key="j">
          <span v-if="j > 0" class="text-tertiary" aria-hidden="true"> · </span>
          <a v-if="f.link" href="#" class="underline decoration-strong underline-offset-2 hover:text-primary" @click.prevent>{{ f.text }}</a>
          <span v-else>{{ f.text }}</span>
        </template>
      </p>
    </li>
  </ul>
</template>

<style scoped>
.surf-timeline {
  display: grid;
  grid-template-columns: 3.25rem 0.875rem minmax(0, 1fr);
  column-gap: 0.5rem;
  padding-inline: 0.75rem;
}
.surf-timeline-facts {
  grid-column: 3;
}
</style>
