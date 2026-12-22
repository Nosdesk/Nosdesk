<!--
Your helpdesk: every area, one line each, so a newcomer knows what exists
before they need it (Grossman et al. 2009, in 09-synthesis). The same areas
and icons as the sidebar; an area the workspace hides from this person is
left out, as the sidebar leaves it out.
-->
<script setup lang="ts">
import { computed } from 'vue'
import Icon from '@/components/common/Icon.vue'
import type { IconName } from '@/components/common/icons'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'

const { assetsVisible } = useWorkspaceCapabilities()

const areas = computed(() => {
  const all: { id: string; icon: IconName; titleKey: string; noteKey: string; shown: boolean }[] = [
    { id: 'home', icon: 'home', titleKey: 'nav-dashboard', noteKey: 'setup-flow-areas-home', shown: true },
    { id: 'tickets', icon: 'ticket', titleKey: 'nav-tickets', noteKey: 'setup-flow-areas-tickets', shown: true },
    { id: 'projects', icon: 'project', titleKey: 'nav-projects', noteKey: 'setup-flow-areas-projects', shown: true },
    { id: 'assets', icon: 'device', titleKey: 'nav-assets', noteKey: 'setup-flow-areas-assets', shown: assetsVisible.value },
    { id: 'people', icon: 'team', titleKey: 'nav-users', noteKey: 'setup-flow-areas-people', shown: true },
    { id: 'docs', icon: 'book', titleKey: 'nav-documentation', noteKey: 'setup-flow-areas-docs', shown: true },
  ]
  return all.filter((a) => a.shown)
})
</script>

<template>
  <ul class="flex flex-col gap-4">
    <li v-for="a in areas" :key="a.id" class="flex items-start gap-3">
      <span aria-hidden="true" class="flex h-9 w-9 shrink-0 items-center justify-center rounded-md bg-accent/10 text-accent-on-tint">
        <Icon :name="a.icon" size="md" />
      </span>
      <span class="flex min-w-0 flex-col gap-0.5">
        <span class="text-sm font-medium text-primary">{{ $t(a.titleKey) }}</span>
        <span class="text-sm text-secondary">{{ $t(a.noteKey) }}</span>
      </span>
    </li>
  </ul>
</template>
