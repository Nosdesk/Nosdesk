<script setup lang="ts">
/**
 * Erase a contact of this workspace, for its admins: what goes, what stays
 * unlinked, a warning when they have open requests, then "confirm it's you"
 * and it happens at once. Shows nothing when the server says the person
 * isn't one the workspace can erase (an account, or someone it can't see).
 * A hold, placed or released here, stops an erasure until it's released.
 */
import { computed, ref, watch } from 'vue';
import { useFluent } from 'fluent-vue';
import Button from '@/components/common/Button.vue';
import Callout from '@/components/common/Callout.vue';
import FormTextarea from '@/components/common/FormTextarea.vue';
import Icon from '@/components/common/Icon.vue';
import Modal from '@/components/Modal.vue';
import ConfirmIdentity from '@/components/auth/ConfirmIdentity.vue';
import { useToastStore } from '@nosdesk/core/stores/toast';
import { extractErrorMessage } from '@/utils/errors';
import {
  personErasureService,
  type ErasureCheck,
} from '@nosdesk/core/services/personErasureService';

const props = defineProps<{ uuid: string; name: string }>();
const emit = defineEmits<{ (e: 'erased'): void }>();

const { $t: t } = useFluent();
const toast = useToastStore();

const check = ref<ErasureCheck | null>(null);

async function load(): Promise<void> {
  try {
    check.value = await personErasureService.check(props.uuid);
  } catch {
    // Not one of the workspace's contacts, or not for this viewer.
    check.value = null;
  }
}
watch(() => props.uuid, load, { immediate: true });

const preview = computed(() => check.value?.preview ?? null);
const hold = computed(() => check.value?.hold ?? null);
/** Why the person can't be erased, as copy; null when they can be. */
const refusalText = computed<string | null>(() => {
  switch (check.value?.refusal) {
    case 'held':
      return t('person-erasure-refused-held');
    case 'account':
      return t('person-erasure-refused-account');
    case 'named_elsewhere':
      return t('person-erasure-refused-named-elsewhere');
    case 'absorbed':
      return t('person-erasure-refused-absorbed');
    case 'already_erased':
      return t('person-erasure-refused-already-erased');
    default:
      return null;
  }
});
// An account the workspace can only remove: the delete above covers it.
const visible = computed(
  () => !!check.value && check.value.refusal !== 'account' && check.value.refusal !== 'already_erased',
);

const showModal = ref(false);
const identity = ref<InstanceType<typeof ConfirmIdentity> | null>(null);
const identityReady = ref(false);
const erasing = ref(false);
const error = ref<string | null>(null);

function openModal(): void {
  error.value = null;
  identityReady.value = false;
  showModal.value = true;
}

async function erase(): Promise<void> {
  if (erasing.value || !identityReady.value) return;
  erasing.value = true;
  error.value = null;
  try {
    if (!(await identity.value?.confirm())) return;
    await personErasureService.erase(props.uuid);
    showModal.value = false;
    toast.success(t('person-erasure-done'));
    emit('erased');
  } catch (e) {
    error.value = extractErrorMessage(e, t('person-erasure-failed'));
    void identity.value?.refresh();
  } finally {
    erasing.value = false;
  }
}

const holdReason = ref('');
const holdBusy = ref(false);
const showHoldForm = ref(false);

async function placeHold(): Promise<void> {
  const reason = holdReason.value.trim();
  if (!reason) return;
  holdBusy.value = true;
  try {
    await personErasureService.placeHold(props.uuid, reason);
    holdReason.value = '';
    showHoldForm.value = false;
    await load();
  } catch (e) {
    toast.error(extractErrorMessage(e, t('person-erasure-hold-failed')));
  } finally {
    holdBusy.value = false;
  }
}

async function releaseHold(): Promise<void> {
  holdBusy.value = true;
  try {
    await personErasureService.releaseHold(props.uuid);
    await load();
  } catch (e) {
    toast.error(extractErrorMessage(e, t('person-erasure-hold-failed')));
  } finally {
    holdBusy.value = false;
  }
}
</script>

<template>
  <Callout v-if="visible" severity="error">
    <template #header>
      <p class="font-medium text-primary">{{ t('person-erasure-title') }}</p>
      <p class="text-secondary mt-0.5">{{ t('person-erasure-subtitle') }}</p>
    </template>

    <div class="p-6 flex flex-col gap-4">
      <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div class="flex-1 flex flex-col gap-1">
          <h3 class="text-base font-medium text-primary">{{ t('person-erasure-action-title') }}</h3>
          <p class="text-sm text-secondary">
            {{ refusalText ?? t('person-erasure-action-description', { name }) }}
          </p>
        </div>
        <Button variant="danger" icon="eraser" :disabled="!preview" @click="openModal">
          {{ t('person-erasure-button') }}
        </Button>
      </div>

      <div class="flex flex-col gap-2 border-t border-default pt-4">
        <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
          <p class="text-sm text-secondary">
            {{ hold ? t('person-erasure-hold-on', { reason: hold.reason }) : t('person-erasure-hold-off') }}
          </p>
          <Button
            v-if="hold"
            variant="secondary"
            size="sm"
            :loading="holdBusy"
            @click="releaseHold"
          >
            {{ t('person-erasure-hold-release') }}
          </Button>
          <Button
            v-else-if="!showHoldForm"
            variant="secondary"
            size="sm"
            @click="showHoldForm = true"
          >
            {{ t('person-erasure-hold-place') }}
          </Button>
        </div>
        <form v-if="!hold && showHoldForm" class="flex flex-col gap-2" @submit.prevent="placeHold">
          <FormTextarea
            v-model="holdReason"
            :label="t('person-erasure-hold-reason')"
            :rows="2"
            maxlength="500"
          />
          <div class="flex gap-2">
            <Button type="submit" size="sm" class="ml-auto" :loading="holdBusy" :disabled="!holdReason.trim()">
              {{ t('person-erasure-hold-place') }}
            </Button>
          </div>
        </form>
      </div>
    </div>
  </Callout>

  <Modal :show="showModal" :title="t('person-erasure-modal-title')" @close="showModal = false">
    <div v-if="preview" class="flex flex-col gap-4">
      <div class="bg-status-error/20 border border-status-error/50 rounded-lg p-4">
        <div class="flex gap-3">
          <Icon name="warning" size="lg" class="text-status-error-ui flex-shrink-0" />
          <div class="flex flex-col gap-2 text-sm text-status-error">
            <p class="font-medium">{{ t('person-erasure-modal-warning', { name }) }}</p>
            <p>{{ t('person-erasure-modal-removes') }}</p>
            <ul class="list-disc list-inside flex flex-col gap-1">
              <li>{{ t('person-erasure-item-identity', { addresses: preview.addresses }) }}</li>
              <li>{{ t('person-erasure-item-sessions', { sessions: preview.sessions }) }}</li>
              <li v-if="preview.requested_tickets === 'delete'">
                {{ t('person-erasure-item-tickets-deleted', { count: preview.tickets_requested }) }}
              </li>
            </ul>
            <p>{{ t('person-erasure-modal-keeps') }}</p>
            <ul class="list-disc list-inside flex flex-col gap-1">
              <li>{{ t('person-erasure-item-comments', { comments: preview.comments, attachments: preview.attachments }) }}</li>
              <li v-if="preview.requested_tickets === 'keep'">
                {{ t('person-erasure-item-tickets-kept', { count: preview.tickets_requested }) }}
              </li>
            </ul>
          </div>
        </div>
      </div>

      <Callout v-if="preview.open_tickets_requested > 0" severity="warning">
        <p class="p-4 text-sm text-primary">
          {{
            preview.requested_tickets === 'delete'
              ? t('person-erasure-open-tickets-deleted', { count: preview.open_tickets_requested })
              : t('person-erasure-open-tickets-kept', { count: preview.open_tickets_requested })
          }}
        </p>
      </Callout>

      <ConfirmIdentity ref="identity" v-model:ready="identityReady" @submit="erase" />
      <p v-if="error" class="text-sm text-status-error">{{ error }}</p>

      <div class="flex justify-end gap-3 pt-2">
        <Button variant="secondary" :disabled="erasing" @click="showModal = false">
          {{ t('person-erasure-cancel') }}
        </Button>
        <Button variant="danger" :loading="erasing" :disabled="erasing || !identityReady" @click="erase">
          {{ t('person-erasure-confirm') }}
        </Button>
      </div>
    </div>
  </Modal>
</template>
