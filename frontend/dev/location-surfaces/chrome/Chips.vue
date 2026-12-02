<!--
Development only: filter chips in one row that scrolls sideways on a phone.
The chosen chip is filled and says so to assistive tech.
-->
<script setup lang="ts">
defineProps<{ options: string[]; selected: string; label: string }>()
</script>

<template>
  <div class="flex gap-1.5 overflow-x-auto" role="group" :aria-label="label">
    <button
      v-for="o in options"
      :key="o"
      type="button"
      class="shrink-0 rounded-full border px-2.5 py-0.5 text-xs pointer-coarse:min-h-9 pointer-coarse:px-3"
      :class="o === selected ? 'border-strong bg-surface-hover font-medium text-primary' : 'border-default text-secondary hover:text-primary'"
      :aria-pressed="o === selected"
    >
      {{ o }}
    </button>
  </div>
</template>
