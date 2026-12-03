<!--
A person's client on their profile (location 1.2, P15): which of the
workspace's clients they belong to, and a picker to change it.

One client per person per workspace (decision A4). Staff set it by hand,
which counts as trusted: it is their own record. A person can also have
joined by their address's domain, an import or the directory; changing it
here makes it staff's choice from then on.

Read from the person's row in the sync pool, where staff (and nobody
else) get `client_id`, so it paints with the page. Staff only, and only
once the workspace has a client.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import * as pool from '@nosdesk/core/sync/pool'
import { useEntity } from '@nosdesk/core/sync/composables'
import { clientsKeys, clientsService } from '@nosdesk/core/services/clientsService'
import type { ClientSource } from '@nosdesk/core/types/clients'
import AlertMessage from '@/components/common/AlertMessage.vue'
import SectionCard from '@/components/common/SectionCard.vue'
import ClientPicker from '@/components/clients/ClientPicker.vue'
import { useClients } from '@/composables/useClients'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { extractErrorMessage } from '@/utils/errors'

const props = defineProps<{ uuid: string }>()

const { $t } = useFluent()
const queryCache = useWorkspaceQueryCache()
const { nameOf } = useClients()

const row = useEntity<{ uuid: string; client_id?: number | null }>('user', () => props.uuid)
const clientId = computed(() => row.value?.client_id ?? null)

/** How they came to belong, once this page has changed it. The pool
 *  carries the client only. */
const source = ref<ClientSource | null>(null)
const saving = ref(false)
const error = ref<string | null>(null)

async function change(next: number | null): Promise<void> {
  if (next === clientId.value || saving.value) return
  const before = clientId.value
  saving.value = true
  error.value = null
  // At once on the page; the live stream sends the same a moment later.
  if (row.value) pool.patch('user', props.uuid, { client_id: next })
  try {
    const now = await clientsService.setPersonClient(props.uuid, next)
    source.value = now.client_source
    for (const id of [before, next]) {
      if (id != null) void queryCache.invalidateQueries({ key: clientsKeys.brief(id) })
    }
  } catch (e) {
    if (row.value) pool.patch('user', props.uuid, { client_id: before })
    error.value = extractErrorMessage(e, $t('clients-save-failed'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <SectionCard content-padding="p-4" data-testid="user-client">
    <template #title>{{ $t('user-client-title') }}</template>
    <template v-if="clientId != null" #headerActions>
      <RouterLink :to="`/clients/${clientId}`" class="text-xs font-medium text-accent hover:underline">{{ $t('places-open-page') }}</RouterLink>
    </template>
    <div class="flex flex-col gap-2">
      <ClientPicker
        :model-value="clientId"
        :aria-label="$t('user-client-title')"
        :disabled="saving"
        size="sm"
        @update:model-value="change"
      />
      <p class="text-xs text-secondary max-md:text-sm">
        {{ source === 'manual' && clientId != null ? $t('user-client-set-by-hand', { client: nameOf(clientId) ?? '' }) : $t('user-client-hint') }}
      </p>
      <AlertMessage v-if="error" type="error" :message="error" />
    </div>
  </SectionCard>
</template>
