<!--
Development only: the desktop sidebar, drawn from Navbar's classes without
its router and stores. Places sits between Assets and People (section 10).
-->
<script setup lang="ts">
import Icon from '@/components/common/Icon.vue'
import type { IconName } from '@/components/common/icons'

defineProps<{
  active: 'tickets' | 'assets' | 'places'
  workspace: string
}>()

const groups: Array<{ name: string; links: Array<{ id: string; icon: IconName; label: string }> }> = [
  {
    name: 'Work',
    links: [
      { id: 'home', icon: 'home', label: 'Home' },
      { id: 'tickets', icon: 'ticket', label: 'Tickets' },
      { id: 'day', icon: 'calendar', label: 'My day' },
      { id: 'inbox', icon: 'inbox', label: 'Inbox' },
    ],
  },
  {
    name: 'Resources',
    links: [
      { id: 'assets', icon: 'device', label: 'Assets' },
      { id: 'places', icon: 'mapPin', label: 'Places' },
      { id: 'people', icon: 'team', label: 'People' },
      { id: 'docs', icon: 'book', label: 'Docs' },
    ],
  },
]
</script>

<template>
  <div class="flex h-dvh bg-app text-primary">
    <nav class="flex w-56 shrink-0 flex-col gap-3 border-r border-default bg-surface p-2" aria-label="Primary">
      <div class="flex h-12 items-center px-2.5">
        <span class="truncate text-sm font-semibold">{{ workspace }}</span>
      </div>
      <div class="flex h-7 items-center justify-between gap-2 rounded-md border border-default bg-surface-alt px-2.5 text-secondary">
        <span class="flex items-center gap-2"><Icon name="search" /><span class="text-sm">Search</span></span>
        <kbd class="rounded border border-default bg-surface px-1 font-mono text-xs text-tertiary">⌘K</kbd>
      </div>
      <div v-for="g in groups" :key="g.name" class="flex flex-col gap-0.5">
        <span class="px-2.5 py-1 text-2xs font-medium uppercase tracking-wide text-tertiary">{{ g.name }}</span>
        <a
          v-for="l in g.links"
          :key="l.id"
          href="#"
          class="flex items-center gap-2.5 rounded-md px-2.5 py-1.5"
          :class="l.id === active ? 'bg-surface-alt font-medium text-primary' : 'text-secondary hover:bg-surface-hover hover:text-primary'"
          :aria-current="l.id === active ? 'page' : undefined"
          @click.prevent
        >
          <Icon :name="l.icon" />
          <span class="text-sm">{{ l.label }}</span>
        </a>
      </div>
    </nav>
    <div class="flex min-w-0 flex-1 flex-col">
      <slot />
    </div>
  </div>
</template>
