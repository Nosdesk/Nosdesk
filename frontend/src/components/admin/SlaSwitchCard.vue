<script setup lang="ts">
/**
 * SLA on or off, at the top of the SLA admin page (decision 16). New
 * workspaces start with SLA off; an existing one still timing every ticket
 * against the untouched Default policy is offered the switch in one line.
 * Either direction asks first: turning SLA on times new tickets only, and
 * turning it off means open tickets stay untimed if it comes back.
 *
 * The workspace's Features page (F5) will carry the same control beside the
 * other features; this card is the SLA page's own way in.
 */
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import {
  workspaceFeaturesService,
  type AdminWorkspaceFeatures,
} from '@nosdesk/core/services/workspaceFeaturesService'
import { applyWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import SectionCard from '@/components/common/SectionCard.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import ConfirmModal from '@/components/common/ConfirmModal.vue'
import Button from '@/components/common/Button.vue'

const fluent = useFluent()
const t = (key: string) => fluent.$t(key)

const FEATURES_KEY = ['workspace', 'features', 'admin'] as const
const queryCache = useWorkspaceQueryCache()
const featuresQuery = useWorkspaceQuery({
  key: FEATURES_KEY,
  query: () => workspaceFeaturesService.getAdmin(),
})

const slaOn = computed(
  () => featuresQuery.data.value?.features.find((f) => f.key === 'sla')?.state !== 'off',
)
const loaded = computed(() => featuresQuery.data.value != null)
const showPrompt = computed(
  () => featuresQuery.data.value?.prompts.sla_default_untouched === true,
)

/** The state the admin asked for, waiting on the confirmation. */
const pending = ref<'shown' | 'off' | null>(null)
const saving = ref(false)
const error = ref<string | null>(null)

function ask(on: boolean): void {
  error.value = null
  pending.value = on ? 'shown' : 'off'
}

async function confirm(): Promise<void> {
  const state = pending.value
  if (!state) return
  saving.value = true
  try {
    const view: AdminWorkspaceFeatures = await workspaceFeaturesService.set('sla', state)
    queryCache.setQueryData(FEATURES_KEY, view)
    // Chrome follows now; the next delta confirms it with `sla_enabled`.
    applyWorkspaceFeatures(Object.fromEntries(view.features.map((f) => [f.key, f.state])))
    pending.value = null
  } catch {
    error.value = t('admin-sla-switch-error')
    pending.value = null
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <SectionCard content-padding="p-4 sm:p-5" data-setting-anchor="sla-switch">
    <template #title>{{ $t('admin-sla-switch-heading') }}</template>
    <div class="flex flex-col gap-3">
      <ToggleSwitch
        :model-value="slaOn"
        :disabled="!loaded || saving"
        :label="$t('admin-sla-switch-label')"
        :description="slaOn ? $t('admin-sla-switch-on-desc') : $t('admin-sla-switch-off-desc')"
        @update:model-value="ask"
      />
      <div
        v-if="showPrompt"
        class="flex flex-wrap items-center gap-3 rounded-md border border-subtle bg-surface-alt px-3 py-2"
        data-testid="sla-default-prompt"
      >
        <p class="text-sm text-secondary flex-1 min-w-[12rem]">{{ $t('admin-sla-default-prompt') }}</p>
        <Button size="sm" variant="secondary" :disabled="saving" @click="ask(false)">
          {{ $t('admin-sla-default-prompt-action') }}
        </Button>
      </div>
      <p v-if="error" class="text-sm text-status-error">{{ error }}</p>
    </div>
  </SectionCard>

  <ConfirmModal
    :show="pending !== null"
    :variant="pending === 'off' ? 'warning' : 'info'"
    :title="pending === 'off' ? $t('admin-sla-turn-off-title') : $t('admin-sla-turn-on-title')"
    :message="pending === 'off' ? $t('admin-sla-turn-off-message') : $t('admin-sla-turn-on-message')"
    :confirm-label="pending === 'off' ? $t('admin-sla-turn-off-confirm') : $t('admin-sla-turn-on-confirm')"
    :loading="saving"
    @confirm="confirm"
    @close="pending = null"
  />
</template>
