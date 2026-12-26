<!--
  The one form for what a person sends from the Help page: a problem report,
  a feature request or a request for help. A problem also carries the page the
  person came from, the build, and the recent route and API breadcrumbs.
  Nothing is sent until they press Send; the sent row comes back to the page,
  which shows it in Your requests at once.
-->
<template>
  <Modal :show="isOpen" :title="$t(`feedback-form-title-${kind}`)" size="sm" @close="close">
    <form class="flex flex-col gap-4" @submit.prevent="handleSubmit">
      <p class="text-sm text-secondary" data-testid="feedback-destination">
        {{ destination }}
      </p>

      <FormTextarea
        :id="`feedback-body-${kind}`"
        v-model="body"
        :label="$t(`feedback-form-label-${kind}`)"
        :placeholder="$t(`feedback-form-placeholder-${kind}`)"
        :description="$t('feedback-form-hint')"
        :rows="5"
        :maxlength="4000"
        :error="tooLong ? $t('feedback-form-too-long') : undefined"
        :disabled="loading"
        required
      />

      <p v-if="kind !== 'problem'" class="text-xs text-tertiary">{{ $t('help-terms') }}</p>

      <AlertMessage v-if="error" type="error" :message="error" />

      <div class="flex gap-3 pt-2">
        <Button type="button" variant="secondary" class="flex-1" :disabled="loading" @click="close">
          {{ $t('feedback-form-cancel') }}
        </Button>
        <Button type="submit" class="flex-1" :loading="loading" :disabled="!canSubmit">
          {{ $t('feedback-form-send') }}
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
import FormTextarea from '@/components/common/FormTextarea.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import { isHostedDeploymentRef } from '@nosdesk/core/services/instanceConfig'
import {
  feedbackService,
  type FeedbackKind,
  type OwnFeedback,
  type SendFeedback,
} from '@nosdesk/core/services/bugReportsService'
import { getSessionId } from '@/services/diagnostics/session'
import { snapshot as snapshotBreadcrumbs } from '@/services/diagnostics/breadcrumbs'
import { scrubUrl } from '@/services/diagnostics/scrubUrl'

const props = withDefaults(
  defineProps<{
    isOpen: boolean
    kind: FeedbackKind
    /** The page a problem was seen on: where the person came to Help from. */
    page?: string
    /** Words to start from, such as the search that found nothing. */
    initialBody?: string
    /** The search that led here, sent with the request. */
    query?: string
  }>(),
  { page: '', initialBody: '', query: '' },
)
const emit = defineEmits<{
  (e: 'close'): void
  (e: 'sent', request: OwnFeedback): void
}>()

const fluent = useFluent()
const body = ref('')
const loading = ref(false)
const error = ref('')

// Who reads it differs by deployment: on Cloud the Nosdesk team; self-hosted,
// the server's own administrators.
const hosted = isHostedDeploymentRef
const destination = computed(() => {
  const where = hosted.value ? 'hosted' : 'self-hosted'
  return props.kind === 'problem'
    ? fluent.$t(`feedback-form-context-problem-${where}`)
    : fluent.$t(`feedback-form-to-${where}`)
})

// The server stores under 4096 bytes; accented and non-Latin text reaches
// that before the 4000 characters the box allows.
const MAX_BODY_BYTES = 4095
const tooLong = computed(() => new TextEncoder().encode(body.value.trim()).length > MAX_BODY_BYTES)
const canSubmit = computed(() => body.value.trim().length > 0 && !tooLong.value && !loading.value)

watch(
  () => props.isOpen,
  (open) => {
    if (open) {
      body.value = props.initialBody
      loading.value = false
      error.value = ''
    }
  },
  { immediate: true },
)

function buildPayload(): SendFeedback {
  const payload: SendFeedback = {
    kind: props.kind,
    body: body.value.trim(),
    session_id: getSessionId(),
    build_sha: (import.meta.env.VITE_BUILD_SHA as string | undefined) || 'dev',
    occurred_at: new Date().toISOString(),
  }
  if (props.query.trim()) payload.query = props.query.trim()
  if (props.kind === 'problem') {
    payload.context = {
      url: scrubUrl(props.page || window.location.pathname),
      breadcrumbs: snapshotBreadcrumbs(),
      user_agent: navigator.userAgent,
      viewport: { w: window.innerWidth, h: window.innerHeight },
    }
  }
  return payload
}

async function handleSubmit() {
  if (!canSubmit.value) return
  loading.value = true
  error.value = ''
  try {
    const sent = await feedbackService.send(buildPayload())
    emit('sent', sent)
    emit('close')
  } catch {
    error.value = fluent.$t('feedback-form-error')
  } finally {
    loading.value = false
  }
}

function close() {
  if (!loading.value) emit('close')
}
</script>
