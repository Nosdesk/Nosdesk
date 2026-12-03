<!--
A client chosen in Places: in the pane on desktop and in the sheet on a
phone, beside a map fitted to its sites (02-experience.md 5.1, "scope
drives the map").

Its name, a link to its own page, what it holds at its sites, then its
sites as rows that choose each one. Everything here is already in the
pool, so it paints at once.
-->
<script setup lang="ts">
import { TEXT_ACTION } from './styles'
import PlaceTree from './PlaceTree.vue'
import type { PlaceTreeRow } from './placesModel'

defineProps<{
  clientId: number
  name: string
  code?: string | null
  archived?: boolean
  /** "3 sites · 28 assets · 2 open tickets". */
  counts: string
  /** Its sites, one row each. */
  sites: PlaceTreeRow[]
  phone?: boolean
}>()

const emit = defineEmits<{ select: [id: string] }>()
</script>

<template>
  <div class="flex flex-col" :class="phone ? 'gap-3' : 'gap-4'" data-testid="client-summary">
    <div class="flex flex-col gap-0.5">
      <p class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-client-label') }}</p>
      <h2 class="font-semibold text-primary [overflow-wrap:anywhere]" :class="phone ? 'text-lg' : 'text-base'">
        {{ name }}<span v-if="code" class="ml-2 text-sm font-normal tabular-nums text-tertiary">{{ code }}</span>
      </h2>
      <p class="text-secondary" :class="phone ? 'text-base' : 'text-sm'">{{ counts }}</p>
      <p v-if="archived" class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-archived') }}</p>
    </div>

    <div class="flex flex-wrap items-center gap-x-5 gap-y-2" :class="phone ? 'text-base' : 'text-sm'">
      <RouterLink :to="`/clients/${clientId}`" :class="TEXT_ACTION" data-testid="client-open-page">{{ $t('places-open-page') }}</RouterLink>
    </div>

    <div v-if="sites.length" class="flex flex-col gap-1">
      <h3 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-segment-sites') }}</h3>
      <PlaceTree :rows="sites" :touch="phone" :label="$t('places-segment-sites')" class="-mx-1" @select="emit('select', $event)" />
    </div>
  </div>
</template>
