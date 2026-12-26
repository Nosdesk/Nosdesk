<!--
A place written with its path (a location is never named without where it
sits): `Head office › Level 1 › Studio B`. Each level but the last is a
link. With `collapse`, the middle folds to an ellipsis; the ends never do.
-->
<script setup lang="ts">
import { computed } from 'vue'
import type { RouteLocationRaw } from 'vue-router'

export interface PathPart {
  name: string
  to?: RouteLocationRaw
}

const props = defineProps<{ parts: PathPart[]; collapse?: boolean }>()

const shown = computed<(PathPart | null)[]>(() =>
  props.collapse && props.parts.length > 2 ? [props.parts[0], null, props.parts[props.parts.length - 1]] : props.parts,
)
</script>

<template>
  <span :aria-label="parts.map((p) => p.name).join(', ')">
    <template v-for="(p, i) in shown" :key="i">
      <span v-if="i > 0" class="text-tertiary" aria-hidden="true"> › </span>
      <span v-if="p === null" class="text-tertiary" aria-hidden="true">…</span>
      <RouterLink v-else-if="p.to && i < shown.length - 1" :to="p.to" class="text-secondary hover:text-primary hover:underline">{{ p.name }}</RouterLink>
      <span v-else :class="i < shown.length - 1 ? 'text-secondary' : 'text-primary'">{{ p.name }}</span>
    </template>
  </span>
</template>
