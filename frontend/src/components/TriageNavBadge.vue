<script setup lang="ts">
/**
 * The Tickets nav item's count of tickets waiting for triage. A link of its
 * own, beside the item's (a link can't hold another), to the Triage view.
 * Renders nothing at zero. Positioning is the parent's.
 */
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { TRIAGE_VIEW_PATH } from '@/composables/useTriageCount'

const props = defineProps<{ count: number }>()

const display = computed(() => (props.count > 99 ? '99+' : String(props.count)))
</script>

<template>
  <RouterLink
    v-if="count > 0"
    :to="TRIAGE_VIEW_PATH"
    class="inline-flex items-center justify-center min-w-[18px] h-[18px] px-1 rounded-full bg-accent text-on-accent text-xs font-bold leading-none focus:outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-1"
    :aria-label="$t('nav-triage-count-label', { count })"
    :title="$t('nav-triage-count-label', { count })"
  >
    {{ display }}
  </RouterLink>
</template>
