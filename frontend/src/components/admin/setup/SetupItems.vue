<script setup lang="ts">
/**
 * Settings as they are: a label and its current value per line. A long value
 * (an address) sits under its label; the rest sit beside it and drop under it
 * when the text is large. An address breaks after its @ and its dots before
 * it breaks a word.
 */
import type { SetupItem } from './setupRows'

defineProps<{ items: SetupItem[] }>()

const parts = (value: string) => (value.includes('@') ? value.split(/(?<=[@.])/) : [value])
</script>

<template>
  <dl class="flex flex-col gap-1.5">
    <div
      v-for="item in items"
      :key="item.label"
      class="flex gap-x-3"
      :class="item.wide ? 'flex-col' : 'flex-wrap items-baseline'"
    >
      <dt
        class="shrink-0 text-sm leading-[1.45] text-secondary"
        :class="item.wide ? '' : 'w-[9em]'"
      >
        {{ item.label }}
      </dt>
      <dd
        v-for="value in item.values"
        :key="value"
        class="min-w-[7em] flex-1 text-sm leading-[1.45] text-primary [overflow-wrap:anywhere]"
        :class="item.wide ? 'font-medium' : ''"
        data-test="setup-item-value"
      >
        <template v-for="(part, i) in parts(value)" :key="i">{{ part }}<wbr /></template>
      </dd>
    </div>
  </dl>
</template>
