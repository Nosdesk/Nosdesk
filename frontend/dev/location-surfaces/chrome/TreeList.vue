<!--
Development only: the rows of a place tree. Two lines: the name, then the
town and the counts in words in the secondary size (principle 4: no badges,
no dots, a zero left out). One gutter holds the disclosure arrow, so names
at one level share a line whether or not they open.
-->
<script setup lang="ts">
import { computed } from 'vue'
import Icon from '@/components/common/Icon.vue'

export interface TreeRow {
  id: string
  level: number
  name: string
  /** The secondary line: a town, the counts, or "No fixed address". */
  sub?: string
  /** A figure at the right edge. */
  aside?: string
  /** `true` open, `false` closed, absent for a leaf. */
  open?: boolean
  /** A group heading (a client): it holds sites and isn't one. */
  group?: boolean
}

const props = defineProps<{
  rows: TreeRow[]
  selected?: string | null
  highlighted?: string | null
  /** Phone rows: body-size names and a 44 px target. */
  touch?: boolean
}>()

/** A flat list has no arrows, so it keeps no gutter for them: its names sit
 *  on the pane's own line, under the Find field. */
const nested = computed(() => props.rows.some((r) => r.open !== undefined || r.level > 0))

const emit = defineEmits<{ select: [id: string]; hover: [id: string | null] }>()
</script>

<template>
  <ul class="flex flex-col" role="tree">
    <li v-for="r in rows" :key="r.id" role="none">
      <button
        type="button"
        role="treeitem"
        class="flex w-full items-start gap-1 rounded-md py-1.5 pr-2 text-left"
        :class="[
          r.id === selected ? 'bg-surface-hover' : r.id === highlighted ? 'bg-surface-alt' : 'hover:bg-surface-alt',
          touch ? 'min-h-11' : '',
        ]"
        :style="{ paddingLeft: `${0.25 + r.level * 1}rem` }"
        :aria-expanded="r.open"
        :aria-selected="r.id === selected"
        :aria-level="r.level + 1"
        @click="emit('select', r.id)"
        @pointerenter="emit('hover', r.id)"
        @pointerleave="emit('hover', null)"
      >
        <span v-if="nested" class="flex h-5 w-4 shrink-0 items-center justify-center text-tertiary">
          <Icon v-if="r.open !== undefined" :name="r.open ? 'chevronDown' : 'chevronRight'" size="xs" />
        </span>
        <span class="flex min-w-0 flex-1 flex-col">
          <span class="truncate leading-5" :class="[touch ? 'text-base' : 'text-sm', r.group || r.id === selected ? 'font-medium' : '']">{{ r.name }}</span>
          <span v-if="r.sub" class="leading-5 text-secondary" :class="touch ? 'text-sm' : 'truncate text-xs'">{{ r.sub }}</span>
        </span>
        <span v-if="r.aside" class="shrink-0 leading-5 tabular-nums text-secondary" :class="touch ? 'text-sm' : 'text-xs'">{{ r.aside }}</span>
      </button>
    </li>
  </ul>
</template>
