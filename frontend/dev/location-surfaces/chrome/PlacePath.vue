<!--
Development only: a place written with its path (principle 3). The ends
never shorten; with `collapse`, the middle folds to an ellipsis.
-->
<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ parts: string[]; collapse?: boolean }>()

const shown = computed(() =>
  props.collapse && props.parts.length > 2 ? [props.parts[0], '…', props.parts[props.parts.length - 1]] : props.parts,
)
</script>

<template>
  <span :aria-label="parts.join(', ')">
    <template v-for="(p, i) in shown" :key="i">
      <span v-if="i > 0" class="text-tertiary" aria-hidden="true"> › </span>
      <span aria-hidden="true">{{ p }}</span>
    </template>
  </span>
</template>
