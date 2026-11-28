<script setup lang="ts">
// Why the tickets list shows no rows when the reason isn't "nothing
// matches": the tickets or the view couldn't load, the view is still
// loading, or the URL names a view the list can't show. Shown in place of
// the rows and before any empty-state copy, so a failure never reads as
// "All caught up".
import Button from '@/components/common/Button.vue'

defineProps<{
  title: string
  description?: string
  /** Label of the one action, when there is one (Try again). */
  actionLabel?: string
}>()
const emit = defineEmits<{ (e: 'action'): void }>()
</script>

<template>
  <div
    class="flex-1 flex flex-col items-center justify-center gap-3 px-6 text-center text-sm"
    role="status"
    data-list-notice
  >
    <div class="flex flex-col gap-1">
      <p class="font-medium text-primary">{{ title }}</p>
      <p v-if="description" class="text-xs text-tertiary">{{ description }}</p>
    </div>
    <Button v-if="actionLabel" variant="secondary" size="sm" @click="emit('action')">
      {{ actionLabel }}
    </Button>
  </div>
</template>
