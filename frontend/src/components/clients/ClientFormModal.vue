<!--
Add a client, or edit one: its name, a short code, and notes for staff.

The workspace's first client changes who sees what (decision A8): until
then a requester sees the sites that belong to no client, and from then on
those sites are staff's alone, while each requester sees their own
client's. So the form for the first client says so before it is saved.
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { clientsKeys, clientsService, type ClientEdit } from '@nosdesk/core/services/clientsService'
import type { Client } from '@nosdesk/core/types/clients'
import Modal from '@/components/Modal.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import FormTextarea from '@/components/common/FormTextarea.vue'
import { mirrorClient, useClients } from '@/composables/useClients'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { errorCode, extractErrorMessage } from '@/utils/errors'

const props = defineProps<{
  show: boolean
  /** The client to edit; absent to add one. */
  client?: Client | null
}>()

const emit = defineEmits<{ close: []; saved: [client: Client] }>()

const { $t } = useFluent()
const queryCache = useWorkspaceQueryCache()
const { all } = useClients()

const name = ref('')
const code = ref('')
const notes = ref('')
const saving = ref(false)
const error = ref<string | null>(null)
const nameError = ref<string | null>(null)
const codeError = ref<string | null>(null)

watch(
  () => props.show,
  (open) => {
    if (!open) return
    name.value = props.client?.name ?? ''
    code.value = props.client?.code ?? ''
    notes.value = props.client?.notes ?? ''
    error.value = null
    nameError.value = null
    codeError.value = null
  },
  { immediate: true },
)

const editing = computed(() => !!props.client)
/** The workspace has no client yet: this one changes what requesters see. */
const first = computed(() => !editing.value && all.value.length === 0)

/** A refusal the server tied to a field goes under that field. */
function fieldError(e: unknown): boolean {
  const tag = errorCode(e)
  if (tag === 'NAME_TAKEN') nameError.value = $t('clients-form-name-taken')
  else if (tag === 'CODE_TAKEN') codeError.value = $t('clients-form-code-taken')
  else return false
  return true
}

async function save(): Promise<void> {
  const trimmed = name.value.trim()
  if (!trimmed) {
    nameError.value = $t('clients-form-name-required')
    return
  }
  saving.value = true
  error.value = null
  try {
    let saved: Client
    const text = (v: string) => v.trim() || null
    if (props.client) {
      const edit: ClientEdit = {}
      if (trimmed !== props.client.name) edit.name = trimmed
      if (text(code.value) !== (props.client.code ?? null)) edit.code = text(code.value)
      if (text(notes.value) !== (props.client.notes ?? null)) edit.notes = text(notes.value)
      saved = Object.keys(edit).length > 0 ? await clientsService.updateClient(props.client.id, edit) : props.client
    } else {
      saved = await clientsService.createClient({ name: trimmed, code: text(code.value), notes: text(notes.value) })
    }
    mirrorClient(saved)
    queryCache.setQueryData(clientsKeys.client(saved.id), saved)
    await queryCache.invalidateQueries({ key: clientsKeys.all })
    emit('saved', saved)
  } catch (e) {
    if (!fieldError(e)) error.value = extractErrorMessage(e, $t('clients-save-failed'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <Modal :show="show" :title="editing ? $t('clients-form-edit-title') : $t('clients-form-add-title')" size="md" @close="emit('close')">
    <form class="flex flex-col gap-4" data-testid="client-form" @submit.prevent="save">
      <AlertMessage v-if="error" type="error" :message="error" />

      <FormInput
        v-model="name"
        :label="$t('clients-form-name')"
        :placeholder="$t('clients-form-name-placeholder')"
        :error="nameError ?? undefined"
        required
        autofocus
        maxlength="200"
        @input="nameError = null"
      />
      <FormInput
        v-model="code"
        :label="$t('clients-form-code')"
        :description="$t('clients-form-code-hint')"
        :error="codeError ?? undefined"
        maxlength="32"
        autocomplete="off"
        class="sm:max-w-[12rem]"
        @input="codeError = null"
      />
      <FormTextarea
        v-model="notes"
        :label="$t('clients-form-notes')"
        :description="$t('clients-form-notes-hint')"
        :rows="3"
        :max-rows="8"
      />

      <p v-if="first" class="rounded-lg bg-surface-alt px-3 py-2.5 text-sm text-secondary" data-testid="client-form-first">
        {{ $t('clients-first-note') }}
      </p>
    </form>

    <template #footer>
      <div class="modal-actions">
        <Button variant="ghost" @click="emit('close')">{{ $t('common-cancel') }}</Button>
        <Button :loading="saving" data-testid="client-form-save" @click="save">
          {{ editing ? $t('common-save') : $t('clients-add') }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
