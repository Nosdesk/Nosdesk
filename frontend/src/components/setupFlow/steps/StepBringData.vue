<!--
Coming from somewhere else: what can be brought in today, and the way to it.
Choosing a source leaves the flow for the import page; "Starting fresh" is
Continue. Zendesk is left out until its import has screens (it runs from the
operator CLI and the import API only).
-->
<script setup lang="ts">
import Icon from '@/components/common/Icon.vue'
import type { IconName } from '@/components/common/icons'

const emit = defineEmits<{ leave: [to: string] }>()

const SOURCES: { icon: IconName; titleKey: string; noteKey: string }[] = [
  { icon: 'table', titleKey: 'setup-flow-bring-data-sheet', noteKey: 'setup-flow-bring-data-sheet-note' },
  { icon: 'microsoft', titleKey: 'setup-flow-bring-data-entra', noteKey: 'setup-flow-bring-data-entra-note' },
  { icon: 'move', titleKey: 'setup-flow-bring-data-nosdesk', noteKey: 'setup-flow-bring-data-nosdesk-note' },
]
</script>

<template>
  <ul class="flex flex-col gap-2">
    <li v-for="s in SOURCES" :key="s.titleKey">
      <button
        type="button"
        class="group flex w-full items-start gap-3 rounded-lg border border-default p-3 text-left hover:bg-surface-hover focus-visible:outline-2 focus-visible:outline-accent"
        @click="emit('leave', '/admin/data-import')"
      >
        <span aria-hidden="true" class="flex h-9 w-9 shrink-0 items-center justify-center rounded-md bg-surface-alt text-secondary">
          <Icon :name="s.icon" size="md" />
        </span>
        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
          <span class="text-sm font-medium text-primary">{{ $t(s.titleKey) }}</span>
          <span class="text-xs text-secondary">{{ $t(s.noteKey) }}</span>
        </span>
        <Icon name="chevronRight" size="sm" aria-hidden="true" class="mt-0.5 shrink-0 text-tertiary group-hover:text-secondary" />
      </button>
    </li>
  </ul>
</template>
