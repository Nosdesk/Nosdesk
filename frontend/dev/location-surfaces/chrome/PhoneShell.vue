<!--
Development only: the phone app's chrome, drawn from the same classes as
SiteHeader and the bottom bar in Navbar, without their router and stores.
The app bar holds a back arrow, a title area and one trailing slot; no
frame adds a row for a lone control.
-->
<script setup lang="ts">
import Icon from '@/components/common/Icon.vue'
import type { IconName } from '@/components/common/icons'

withDefaults(
  defineProps<{
    /** Where the back arrow goes, as its accessible name. Omit on a root view. */
    back?: string
    /** The bottom bar's active cell, or `false` for a pushed page that hides it. */
    nav?: 'tickets' | 'day' | 'inbox' | 'more' | false
    /** The page's own background: a reading page is a surface. */
    surface?: boolean
  }>(),
  { back: undefined, nav: 'day', surface: true },
)

const cells: Array<{ id: string; icon: IconName; label: string }> = [
  { id: 'tickets', icon: 'ticket', label: 'Tickets' },
  { id: 'day', icon: 'calendar', label: 'My day' },
  { id: 'inbox', icon: 'inbox', label: 'Inbox' },
  { id: 'search', icon: 'search', label: 'Search' },
  { id: 'more', icon: 'moreHorizontal', label: 'More' },
]
</script>

<template>
  <div class="flex h-dvh flex-col text-primary" :class="surface ? 'bg-surface' : 'bg-app'">
    <header class="relative z-10 flex min-h-14 shrink-0 items-center gap-2 border-b border-default bg-surface px-3 py-2">
      <button
        v-if="back"
        type="button"
        class="-ml-1 inline-flex min-h-11 min-w-11 shrink-0 items-center justify-center rounded text-secondary"
        :aria-label="`Back to ${back}`"
      >
        <Icon name="chevronLeft" size="md" />
      </button>
      <div class="flex min-w-0 flex-1 items-center gap-2" :class="back ? '' : 'pl-1'">
        <slot name="title" />
      </div>
      <slot name="trailing" />
    </header>

    <main class="relative flex min-h-0 flex-1 flex-col overflow-y-auto">
      <slot />
    </main>

    <nav v-if="nav" class="shrink-0 border-t border-default bg-surface-alt" aria-label="Primary">
      <div class="flex h-12 items-center justify-around">
        <button
          v-for="c in cells"
          :key="c.id"
          type="button"
          class="flex min-h-11 flex-1 items-center justify-center rounded-lg p-3"
          :class="c.id === nav ? 'text-accent' : 'text-secondary'"
          :aria-label="c.label"
          :aria-current="c.id === nav ? 'page' : undefined"
        >
          <Icon :name="c.icon" size="lg" />
        </button>
      </div>
    </nav>
  </div>
</template>
