<!--
The strings assets carry for where they are, each with how many assets at
no site carry it, ticked to act on together. One list for Places' sorting
and a site's Inside editor, so both show the same strings the same way.
The whole row ticks its box.
-->
<script setup lang="ts">
import { useId } from 'vue'
import Checkbox from '@/components/common/Checkbox.vue'
import type { TypedLocation } from './typedLocations'

defineProps<{
  rows: readonly TypedLocation[]
  /** The ticked rows' keys. */
  ticked: ReadonlySet<string>
  disabled?: boolean
}>()

const emit = defineEmits<{ tick: [key: string, on: boolean] }>()

const id = useId()
</script>

<template>
  <ul class="flex max-h-72 flex-col overflow-y-auto overscroll-contain rounded-lg border border-default max-md:max-h-[45vh]" data-testid="typed-locations">
    <li
      v-for="(row, i) in rows"
      :key="row.key"
      class="flex min-h-10 items-center gap-3 border-b border-default px-3 last:border-b-0 max-md:min-h-11"
      :data-key="row.key"
    >
      <Checkbox
        :id="`${id}-${i}`"
        :model-value="ticked.has(row.key)"
        :aria-label="row.text"
        :disabled="disabled"
        @update:model-value="emit('tick', row.key, $event)"
      />
      <label :for="`${id}-${i}`" class="min-w-0 flex-1 cursor-pointer truncate py-1.5 text-sm text-primary max-md:text-base">{{ row.text }}</label>
      <span class="shrink-0 text-xs tabular-nums text-secondary max-md:text-sm">{{ $t('places-count-assets', { count: row.assetIds.length }) }}</span>
    </li>
  </ul>
</template>
