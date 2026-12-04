<!--
The strings assets carry for where they are, each with how many assets at
no site carry it, ticked to act on together. One list for Places' sorting
and a site's Inside editor, so both show the same strings the same way.
The whole row ticks its box. A row can also carry actions of its own
(Places' "Move to" a site that already has the string's name): text
actions after the count, under the name on a phone.
-->
<script setup lang="ts">
import { useId } from 'vue'
import Checkbox from '@/components/common/Checkbox.vue'
import { TEXT_ACTION } from './styles'
import type { TypedLocation } from './typedLocations'

/** An action a row offers on its own, said in words. */
export interface TypedRowAction {
  key: string
  label: string
}

const props = defineProps<{
  rows: readonly TypedLocation[]
  /** The ticked rows' keys. */
  ticked: ReadonlySet<string>
  disabled?: boolean
  /** The actions each row offers on its own; none when not given. */
  actions?: (row: TypedLocation) => readonly TypedRowAction[]
}>()

const emit = defineEmits<{ tick: [key: string, on: boolean]; act: [row: TypedLocation, action: string] }>()

const id = useId()

const actionsOf = (row: TypedLocation): readonly TypedRowAction[] => props.actions?.(row) ?? []
</script>

<template>
  <ul class="flex max-h-72 flex-col overflow-y-auto overscroll-contain rounded-lg border border-default max-md:max-h-[45vh]" data-testid="typed-locations">
    <li
      v-for="(row, i) in rows"
      :key="row.key"
      class="flex min-h-10 flex-wrap items-center gap-x-3 border-b border-default px-3 last:border-b-0 max-md:min-h-11"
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
      <div v-if="actionsOf(row).length" class="flex min-w-0 flex-wrap items-center gap-x-3 max-md:basis-full max-md:pb-2 max-md:pl-7">
        <button
          v-for="action in actionsOf(row)"
          :key="action.key"
          type="button"
          class="min-w-0 py-1 text-left text-xs [overflow-wrap:anywhere] max-md:py-1.5 max-md:text-sm"
          :class="TEXT_ACTION"
          :disabled="disabled"
          :data-testid="`typed-action-${action.key}`"
          @click="emit('act', row, action.key)"
        >
          {{ action.label }}
        </button>
      </div>
    </li>
  </ul>
</template>
