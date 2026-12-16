<!--
  The platform admin's answer to one request: its state, the answer, a link
  and the release it is planned for or shipped in, set together. The person
  who sent it sees the result in Your requests and gets the answer by email.
  On Cloud the control plane's console makes the same write.
-->
<template>
  <Modal :show="isOpen" :title="$t('admin-bug-reports-answer-title')" size="md" @close="close">
    <form class="flex flex-col gap-4" @submit.prevent="save">
      <p class="text-sm text-secondary whitespace-pre-line break-words line-clamp-6">{{ request.description }}</p>

      <BaseDropdown
        v-model="state"
        :options="stateOptions"
        :label="$t('admin-bug-reports-answer-state')"
        :disabled="saving"
      />
      <FormTextarea
        id="feedback-answer-text"
        v-model="answer"
        :label="$t('admin-bug-reports-answer-text')"
        :description="answerAllowed ? $t('admin-bug-reports-answer-hint') : $t('admin-bug-reports-answer-needs-state')"
        :rows="5"
        :maxlength="4000"
        :disabled="saving || !answerAllowed"
      />
      <FormInput
        id="feedback-answer-link"
        v-model="link"
        type="url"
        :label="$t('admin-bug-reports-answer-link')"
        placeholder="https://"
        :disabled="saving"
      />
      <FormInput
        v-if="releaseAllowed"
        id="feedback-answer-release"
        v-model="release"
        :label="$t('admin-bug-reports-answer-release')"
        placeholder="1.2.1"
        :disabled="saving"
      />

      <AlertMessage v-if="error" type="error" :message="error" />

      <div class="flex gap-3 pt-2">
        <Button type="button" variant="secondary" class="flex-1" :disabled="saving" @click="close">
          {{ $t('feedback-form-cancel') }}
        </Button>
        <Button type="submit" class="flex-1" :loading="saving">
          {{ $t('admin-bug-reports-answer-save') }}
        </Button>
      </div>
    </form>
  </Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import Modal from '@/components/Modal.vue'
import Button from '@/components/common/Button.vue'
import BaseDropdown from '@/components/common/BaseDropdown.vue'
import FormInput from '@/components/common/FormInput.vue'
import FormTextarea from '@/components/common/FormTextarea.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import type { DropdownOption } from '@/components/common/dropdownOption'
import {
  ANSWERING_STATES,
  FEEDBACK_STATES,
  RELEASE_STATES,
  bugReportsService,
  type BugReportRow,
  type FeedbackState,
} from '@nosdesk/core/services/bugReportsService'

const props = defineProps<{ isOpen: boolean; request: BugReportRow }>()
const emit = defineEmits<{
  (e: 'close'): void
  (e: 'saved', row: BugReportRow): void
}>()

const fluent = useFluent()
const state = ref<FeedbackState>('received')
const answer = ref('')
const link = ref('')
const release = ref('')
const saving = ref(false)
const error = ref('')

const stateOptions = computed<DropdownOption<FeedbackState>[]>(() =>
  FEEDBACK_STATES.map((s) => ({ value: s, label: fluent.$t(`help-state-${s}`) })),
)
const answerAllowed = computed(() => ANSWERING_STATES.includes(state.value))
const releaseAllowed = computed(() => RELEASE_STATES.includes(state.value))

watch(
  () => props.isOpen,
  (open) => {
    if (!open) return
    // Opening a request that nobody has read yet is reading it.
    state.value = props.request.state === 'received' ? 'seen' : props.request.state
    answer.value = props.request.answer ?? ''
    link.value = props.request.link ?? ''
    release.value = props.request.release_version ?? ''
    error.value = ''
  },
  { immediate: true },
)

async function save() {
  saving.value = true
  error.value = ''
  try {
    const row = await bugReportsService.answer(props.request.id, {
      state: state.value,
      answer: answerAllowed.value && answer.value.trim() ? answer.value.trim() : null,
      link: link.value.trim() || null,
      release_version: releaseAllowed.value && release.value.trim() ? release.value.trim() : null,
    })
    emit('saved', row)
    emit('close')
  } catch {
    error.value = fluent.$t('admin-bug-reports-answer-error')
  } finally {
    saving.value = false
  }
}

function close() {
  if (!saving.value) emit('close')
}
</script>
