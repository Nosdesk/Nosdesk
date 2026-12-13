<!--
  Your requests: what this person sent from the Help page, newest first, each
  with its state and any answer. Rows only; the person's own words are shown
  whole, the answer under them.
-->
<template>
  <SectionCard content-padding="">
    <template #title>{{ $t('help-requests-title') }}</template>
    <AlertMessage v-if="error && requests.length === 0" type="error" :message="error" class="m-3" />
    <p v-else-if="requests.length === 0" class="px-3 py-4 text-sm text-secondary">
      {{ $t('help-requests-empty') }}
    </p>
    <ul v-else class="flex flex-col divide-y divide-default">
      <li
        v-for="request in requests"
        :key="request.id"
        :id="`request-${request.id}`"
        class="flex flex-col gap-2 px-3 py-3"
        :class="{ 'bg-accent/5': request.id === focusId }"
        :aria-current="request.id === focusId ? 'true' : undefined"
        data-testid="your-request"
      >
        <div class="flex flex-wrap items-center gap-2">
          <span class="text-sm font-medium text-primary">{{ $t(`help-kind-${request.kind}`) }}</span>
          <StatusPill
            :label="feedbackStateLabel(t, request.state, request.release_version)"
            :tone="feedbackStateTone(request.state)"
            size="xs"
          />
          <span class="ml-auto text-xs text-tertiary">
            {{ $t('help-requests-sent', { date: formatDate(request.received_at) }) }}
          </span>
        </div>
        <p class="text-sm text-secondary whitespace-pre-line break-words">{{ request.body }}</p>
        <p v-if="request.query" class="text-xs text-tertiary">
          {{ $t('help-requests-searched', { query: request.query }) }}
        </p>
        <div
          v-if="request.answer"
          class="flex flex-col gap-1 rounded-lg bg-surface-alt border border-default px-3 py-2"
          data-testid="your-request-answer"
        >
          <span class="text-xs font-medium text-tertiary">
            {{ $t('help-requests-answer-label', { date: formatDate(request.answered_at ?? request.received_at) }) }}
          </span>
          <p class="text-sm text-primary whitespace-pre-line break-words">{{ request.answer }}</p>
        </div>
        <a
          v-if="request.link"
          :href="request.link"
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex items-center gap-1 self-start text-xs font-medium text-accent hover:underline"
        >
          {{ $t('help-requests-link') }}
          <Icon name="openExternal" size="xs" />
        </a>
      </li>
    </ul>
  </SectionCard>
</template>

<script setup lang="ts">
import { nextTick, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import SectionCard from '@/components/common/SectionCard.vue'
import StatusPill from '@/components/common/StatusPill.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Icon from '@/components/common/Icon.vue'
import { formatDate } from '@nosdesk/core/utils/dateUtils'
import type { OwnFeedback } from '@nosdesk/core/services/bugReportsService'
import { feedbackStateLabel, feedbackStateTone } from './feedbackState'

const props = defineProps<{
  requests: OwnFeedback[]
  error?: string
  /** The request a link opened (the answer mail's), brought into view. */
  focusId?: number | null
}>()

watch(
  () => [props.focusId, props.requests.length] as const,
  async ([id]) => {
    if (!id) return
    await nextTick()
    document.getElementById(`request-${id}`)?.scrollIntoView({ block: 'center' })
  },
  { immediate: true },
)

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
</script>
