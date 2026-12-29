<!--
Finish setting up: the setup flow's steps whose real state is still open
(`pendingSteps`), each opening that one step and coming back here. Shown at
the top of Settings, as on iOS; it renders nothing once nothing is open, and
a row leaves when the thing it names is true, never because it was tapped.
-->
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { setupService, type SetupState } from '@nosdesk/core/services/setupService'
import { isTauriRuntime } from '@/platform/runtime'
import Icon from '@/components/common/Icon.vue'
import { pendingKeyOf, pendingSteps, type SetupFlowFacts } from './setupFlowSteps'

const route = useRoute()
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

const facts = computed<SetupFlowFacts>(() => ({
  isAdmin: authStore.isAdmin,
  personalPending: authStore.user?.setup_flow_pending === true,
  inApp: isTauriRuntime(),
  notificationPermission: 'Notification' in window ? Notification.permission : 'unsupported',
  setup: setup.value,
}))
const rows = computed(() => pendingSteps(facts.value))

function stepLink(id: string) {
  return {
    name: 'setup-flow',
    params: { ...(route.params.workspace ? { workspace: route.params.workspace } : {}), step: id },
    query: { return: route.fullPath },
  }
}
</script>

<template>
  <section v-if="rows.length > 0" data-test="finish-setting-up" aria-labelledby="finish-setting-up" class="overflow-hidden rounded-xl border border-default bg-surface">
    <h2 id="finish-setting-up" class="px-4 pb-1 pt-3 text-sm font-semibold text-primary">
      {{ $t('settings-finish-setting-up') }}
    </h2>
    <ul>
      <li v-for="s in rows" :key="s.id">
        <RouterLink
          :to="stepLink(s.id)"
          class="group flex items-center gap-3 px-4 py-3 hover:bg-surface-hover focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
        >
          <span aria-hidden="true" class="flex h-8 w-8 shrink-0 items-center justify-center rounded-md bg-accent/10 text-accent-on-tint">
            <Icon :name="s.icon" size="sm" />
          </span>
          <span class="min-w-0 flex-1 text-sm text-primary">{{ $t(pendingKeyOf(s, facts)) }}</span>
          <Icon name="chevronRight" size="sm" aria-hidden="true" class="shrink-0 text-tertiary group-hover:text-secondary" />
        </RouterLink>
      </li>
    </ul>
    <RouterLink
      v-if="authStore.isAdmin"
      data-test="finish-setting-up-all"
      :to="{ name: 'admin-setup', params: route.params.workspace ? { workspace: route.params.workspace } : {} }"
      class="block border-t border-default px-4 py-2.5 text-sm text-secondary hover:text-primary hover:bg-surface-hover focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
    >
      {{ $t('settings-finish-see-setup') }}
    </RouterLink>
  </section>
</template>
