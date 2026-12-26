<!--
The rows of a place tree: the Sites tree and the Jobs list in Places, and
the Inside tree on a site's page.

Two lines a row: the name, then the town and the counts in words in the
secondary size. No badges and no dots, and a zero is left out. One gutter
holds the disclosure arrow, so names at one level share a line whether or
not they open; a flat list keeps no gutter.

Keys follow the docs tree: up and down move, right opens, left closes (or
steps to the level above), Enter chooses. Pointing at a row tells the map,
so its pin lifts.
-->
<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import Icon from '@/components/common/Icon.vue'
import type { PlaceTreeRow } from './placesModel'

const props = defineProps<{
  rows: PlaceTreeRow[]
  selected?: string | null
  /** The row whose pin the pointer is over. */
  highlighted?: string | null
  /** Phone rows: body-size names and a 44 px target. */
  touch?: boolean
  label: string
  /** Each row ends in a chevron: choosing one goes to its own page. */
  pushes?: boolean
}>()

const emit = defineEmits<{
  select: [id: string]
  toggle: [id: string]
  hover: [id: string | null]
}>()

const root = ref<HTMLElement | null>(null)
const focused = ref<string | null>(null)

/** A flat list has no arrows, so it keeps no gutter for them. */
const nested = computed(() => props.rows.some((r) => r.open !== undefined || r.level > 0))
/** The one row in the tab order: the focused one, the selected one, or the first. */
const tabStop = computed(() => {
  const ids = props.rows.map((r) => r.id as string)
  if (focused.value && ids.includes(focused.value)) return focused.value
  if (props.selected && ids.includes(props.selected)) return props.selected
  return ids[0] ?? null
})

async function focusRow(index: number): Promise<void> {
  const row = props.rows[index]
  if (!row) return
  focused.value = row.id
  await nextTick()
  root.value?.querySelector<HTMLElement>(`[data-row="${row.id}"]`)?.focus()
}

function onKey(event: KeyboardEvent, index: number): void {
  const row = props.rows[index]
  switch (event.key) {
    case 'ArrowDown':
      void focusRow(index + 1)
      break
    case 'ArrowUp':
      void focusRow(index - 1)
      break
    case 'Home':
      void focusRow(0)
      break
    case 'End':
      void focusRow(props.rows.length - 1)
      break
    case 'ArrowRight':
      if (row.open === false) emit('toggle', row.id)
      else if (row.open) void focusRow(index + 1)
      else return
      break
    case 'ArrowLeft':
      if (row.open) emit('toggle', row.id)
      else {
        // To the level above: the nearest earlier row one level out.
        let i = index - 1
        while (i >= 0 && props.rows[i].level >= row.level) i--
        if (i < 0) return
        void focusRow(i)
      }
      break
    case 'Enter':
    case ' ':
      emit('select', row.id)
      break
    default:
      return
  }
  event.preventDefault()
}
</script>

<template>
  <ul ref="root" class="flex flex-col" role="tree" :aria-label="label">
    <li v-for="(r, i) in rows" :key="r.id" role="none">
      <div
        role="treeitem"
        :data-row="r.id"
        :tabindex="r.id === tabStop ? 0 : -1"
        class="flex w-full cursor-pointer items-start gap-1 rounded-md py-1.5 pr-2 text-left outline-none focus-visible:ring-2 focus-visible:ring-accent"
        :class="[
          r.id === selected ? 'bg-surface-hover' : r.id === highlighted ? 'bg-surface-alt' : 'hover:bg-surface-alt',
          touch ? 'min-h-11' : '',
        ]"
        :style="{ paddingLeft: `${0.25 + r.level}rem` }"
        :aria-expanded="r.open"
        :aria-selected="r.id === selected"
        :aria-level="r.level + 1"
        @click="emit('select', r.id)"
        @keydown="onKey($event, i)"
        @focus="focused = r.id"
        @pointerenter="emit('hover', r.id)"
        @pointerleave="emit('hover', null)"
      >
        <span v-if="nested" class="flex h-5 w-4 shrink-0 items-center justify-center text-tertiary">
          <button
            v-if="r.open !== undefined"
            type="button"
            tabindex="-1"
            class="flex h-5 w-4 items-center justify-center rounded hover:text-primary pointer-coarse:relative pointer-coarse:after:absolute pointer-coarse:after:-inset-3"
            :aria-label="r.open ? $t('places-tree-collapse', { name: r.name }) : $t('places-tree-expand', { name: r.name })"
            @click.stop="emit('toggle', r.id)"
          >
            <Icon :name="r.open ? 'chevronDown' : 'chevronRight'" size="xs" />
          </button>
        </span>
        <span class="flex min-w-0 flex-1 flex-col">
          <span
            class="truncate leading-5"
            :class="[touch ? 'text-base' : 'text-sm', r.id === selected ? 'font-medium' : '', r.archived ? 'text-secondary' : 'text-primary']"
          >{{ r.name }}<span v-if="r.archived" class="font-normal text-tertiary"> · {{ $t('places-archived') }}</span></span>
          <span v-if="r.sub" class="leading-5 text-secondary" :class="touch ? 'text-sm' : 'truncate text-xs'">{{ r.sub }}</span>
        </span>
        <span v-if="r.aside" class="shrink-0 leading-5 tabular-nums text-secondary" :class="touch ? 'text-sm' : 'text-xs'">{{ r.aside }}</span>
        <span v-if="pushes" class="flex h-5 shrink-0 items-center text-tertiary" aria-hidden="true"><Icon name="chevronRight" size="xs" /></span>
      </div>
    </li>
  </ul>
</template>
