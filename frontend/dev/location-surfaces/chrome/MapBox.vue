<!--
Development only: the real <LocationMap> on the page's tile source, so the
"Kill tiles" switch reaches every map from one place. `dead` forces the
failure for a frame whose state is the failure.
-->
<script setup lang="ts">
import { computed } from 'vue'
import LocationMap from '@/components/location/LocationMap.vue'
import { DEAD_TILE_SOURCE, tileSource } from '../surface'

defineOptions({ inheritAttrs: false })
const props = defineProps<{ dead?: boolean }>()
const source = computed(() => (props.dead ? DEAD_TILE_SOURCE : tileSource))
</script>

<template>
  <LocationMap v-bind="$attrs" :tile-source="source" />
</template>
