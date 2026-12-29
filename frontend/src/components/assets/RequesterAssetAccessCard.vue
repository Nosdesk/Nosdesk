<script setup lang="ts">
/**
 * Workspace setting: what requesters see of the workspace's assets: all of
 * them, the ones their client owns, or none. Saves on change. Staff always
 * see every asset.
 */
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'

import SegmentedControl from '@/components/common/SegmentedControl.vue'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { extractErrorMessage } from '@/utils/errors'
import {
  assetSettingsService,
  type RequesterAssetVisibility,
} from '@nosdesk/core/services/assetSettingsService'

const { $t: t } = useFluent()
const toast = useToastStore()
const queryCache = useWorkspaceQueryCache()
const KEY = ['asset-settings']
const settings = useWorkspaceQuery({ key: KEY, query: () => assetSettingsService.get() })

const visibility = ref<RequesterAssetVisibility>('all')
const saving = ref(false)

watch(
  () => settings.data.value,
  (s) => {
    if (s) visibility.value = s.requester_visibility
  },
  { immediate: true },
)

const options = computed(() => [
  { value: 'all' as const, label: t('asset-access-all') },
  { value: 'client' as const, label: t('asset-access-client') },
  { value: 'none' as const, label: t('asset-access-none') },
])

const hint = computed(() => {
  switch (visibility.value) {
    case 'none':
      return t('asset-access-none-hint')
    case 'client':
      return t('asset-access-client-hint')
    default:
      return t('asset-access-all-hint')
  }
})

async function choose(next: RequesterAssetVisibility): Promise<void> {
  if (next === visibility.value || saving.value) return
  const previous = visibility.value
  visibility.value = next
  saving.value = true
  try {
    await assetSettingsService.save({ requester_visibility: next })
    await queryCache.invalidateQueries({ key: KEY })
    toast.success(t('asset-access-saved'))
  } catch (e) {
    visibility.value = previous
    toast.error(extractErrorMessage(e, t('asset-access-save-failed')))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section
    data-setting-anchor="asset-requester-access"
    v-if="settings.data.value"
    class="flex flex-col gap-3 bg-surface border border-default rounded-lg p-4"
  >
    <div class="flex flex-col gap-1">
      <h2 class="text-sm font-medium text-primary">{{ t('asset-access-title') }}</h2>
      <p class="text-xs text-secondary">{{ t('asset-access-description') }}</p>
    </div>
    <SegmentedControl
      :model-value="visibility"
      :options="options"
      :aria-label="t('asset-access-title')"
      class="self-start"
      @update:model-value="choose"
    />
    <p class="text-xs text-secondary">{{ hint }}</p>
  </section>
</template>
