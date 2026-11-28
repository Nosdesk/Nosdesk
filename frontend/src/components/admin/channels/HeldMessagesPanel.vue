<script setup lang="ts">
/**
 * Messages a channel held as our own mail sent back to us: a mailbox that
 * forwards into the channel returned one of our notifications or replies.
 * Nothing was created for them. Each can be processed anyway, which opens
 * the ticket (or adds the reply) it would have, as the admin who asked.
 */
import { computed, ref } from 'vue';
import { useFluent } from 'fluent-vue';
import { useQuery, useQueryCache } from '@pinia/colada';

import {
  channelsService,
  type HeldMessage,
  type ProcessHeldResult,
} from '@nosdesk/core/services/channelsService';
import { formatDateTime } from '@nosdesk/core/utils/dateUtils';
import Button from '@/components/common/Button.vue';
import AlertMessage from '@/components/common/AlertMessage.vue';

const props = defineProps<{ channelId: number }>();

const fluent = useFluent();
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args);

const key = computed(() => ['admin-channel-held', props.channelId] as const);
const queryCache = useQueryCache();
const heldQuery = useQuery({
  key: () => key.value,
  query: () => channelsService.listHeld(props.channelId),
});
const held = computed<HeldMessage[]>(() => heldQuery.data.value ?? []);

const REASONS = ['origin_marker', 'own_address', 'own_address_dmarc_fail', 'claims_account'];
function reasonLabel(reason: string): string {
  return REASONS.includes(reason)
    ? t(`admin-channels-held-reason-${reason.replace(/_/g, '-')}`)
    : reason;
}

const processing = ref<number | null>(null);
const result = ref<{ kind: 'success' | 'error'; message: string } | null>(null);

function resultMessage(r: ProcessHeldResult): string {
  if (r.outcome === 'nothing_created' || r.ticket_number === null) {
    return t('admin-channels-held-result-nothing');
  }
  return t(
    r.outcome === 'reply_appended'
      ? 'admin-channels-held-result-reply'
      : 'admin-channels-held-result-ticket',
    { number: r.ticket_number },
  );
}

async function processAnyway(message: HeldMessage) {
  if (processing.value !== null) return;
  processing.value = message.id;
  result.value = null;
  try {
    const r = await channelsService.processHeld(props.channelId, message.id);
    result.value = { kind: 'success', message: resultMessage(r) };
    await queryCache.invalidateQueries({ key: key.value });
  } catch (err) {
    const e = err as { response?: { data?: { error?: string } }; message?: string };
    result.value = {
      kind: 'error',
      message: e.response?.data?.error || e.message || t('admin-channels-held-error'),
    };
  } finally {
    processing.value = null;
  }
}
</script>

<template>
  <div
    v-if="held.length > 0 || result"
    class="bg-surface border border-default rounded-xl p-6 flex flex-col gap-4"
  >
    <div class="flex flex-col gap-1">
      <h2 class="text-lg font-semibold text-primary">{{ t('admin-channels-held-heading') }}</h2>
      <p class="text-sm text-secondary">{{ t('admin-channels-held-description') }}</p>
    </div>

    <AlertMessage v-if="result" :type="result.kind" :message="result.message" />

    <ul v-if="held.length > 0" class="flex flex-col divide-y divide-default">
      <li
        v-for="message in held"
        :key="message.id"
        class="flex flex-col sm:flex-row sm:items-center gap-3 py-3"
      >
        <div class="flex flex-col gap-1 min-w-0 flex-1">
          <span class="text-sm font-medium text-primary truncate">
            {{ message.subject || t('admin-channels-held-no-subject') }}
          </span>
          <span class="text-xs text-secondary truncate">
            {{ message.from || t('admin-channels-held-no-sender') }}
            &middot; {{ formatDateTime(message.received_at) }}
            &middot; {{ reasonLabel(message.reason) }}
          </span>
        </div>
        <Button
          variant="secondary"
          class="w-fit"
          :loading="processing === message.id"
          :disabled="processing !== null"
          @click="processAnyway(message)"
        >
          {{ t('admin-channels-held-process') }}
        </Button>
      </li>
    </ul>
  </div>
</template>
