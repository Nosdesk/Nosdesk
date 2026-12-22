<!--
STUB on design/settings-search; the real component is on design/setup-flow at
this path. Same input (`pendingSteps`), same place (top of Settings, hidden
while searching). Two differences, both to fold into the real one:
  - each row opens where the step lives in Settings (`settingsTo`), because
    this branch has no `setup-flow` route; the real one opens the step;
  - an admin also gets "See all of Setup", the way into /admin/setup.

Finish setting up: the setup flow's steps whose real state is still open,
shown at the top of Settings, as on iOS. It renders nothing once nothing is
open, and a row leaves when the thing it names is true, never because it was
tapped.
-->
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useAuthStore } from '@/stores/auth'
import { setupService, type SetupState } from '@nosdesk/core/services/setupService'
import { isTauriRuntime } from '@/platform'
import Icon from '@/components/common/Icon.vue'
import { pendingSteps } from './setupFlowSteps'

const authStore = useAuthStore()
const setup = ref<SetupState | null>(null)

onMounted(async () => {
  if (!authStore.isAdmin) return
  try {
    setup.value = await setupService.get()
  } catch {
    setup.value = null
  }
})

const rows = computed(() =>
  pendingSteps({
    isAdmin: authStore.isAdmin,
    inApp: isTauriRuntime(),
    notificationPermission:
      typeof window !== 'undefined' && 'Notification' in window ? Notification.permission : 'unsupported',
    setup: setup.value,
  }),
)
</script>

<template>
  <section
    v-if="rows.length > 0"
    aria-labelledby="finish-setting-up"
    class="overflow-hidden rounded-xl border border-default bg-surface"
    data-test="finish-setting-up"
  >
    <h2 id="finish-setting-up" class="px-4 pb-1 pt-3 text-sm font-semibold text-primary">
      {{ $t('settings-finish-setting-up') }}
    </h2>
    <ul>
      <li v-for="s in rows" :key="s.id">
        <RouterLink
          :to="s.settingsTo"
          class="group flex items-center gap-3 px-4 py-3 hover:bg-surface-hover focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
        >
          <span aria-hidden="true" class="flex h-8 w-8 shrink-0 items-center justify-center rounded-md bg-accent/10 text-accent-on-tint">
            <Icon :name="s.icon" size="sm" />
          </span>
          <span class="min-w-0 flex-1 text-sm text-primary">{{ $t(s.pendingKey ?? s.titleKey) }}</span>
          <Icon name="chevronRight" size="sm" aria-hidden="true" class="shrink-0 text-tertiary group-hover:text-secondary" />
        </RouterLink>
      </li>
    </ul>
    <RouterLink
      v-if="authStore.isAdmin"
      to="/admin/setup"
      class="block border-t border-default px-4 py-2.5 text-sm text-accent hover:bg-surface-hover focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
      data-test="finish-setting-up-all"
    >
      {{ $t('settings-finish-setting-up-all') }}
    </RouterLink>
  </section>
</template>
