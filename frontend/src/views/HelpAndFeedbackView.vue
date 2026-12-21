<script setup lang="ts">
/**
 * Help: the one place to find an answer, report a problem, ask for a feature
 * or ask for help, and to see what you sent and its answer (account and
 * settings plan, section 7.4). Reached from the foot of the sidebar, the
 * phone's More sheet and the avatar menu.
 *
 * Where a request goes depends on the deployment. On Cloud it goes to the
 * Nosdesk team. Self-hosted it stays on this server for its administrators,
 * and this server sends nothing anywhere: passing a feature request on to
 * Nosdesk is an administrator's own public GitHub issue, posted by hand.
 *
 * Your requests reads cache-first; a sent request joins it at once as
 * "Received", from the answer of the send itself.
 */
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import { useRoute } from 'vue-router'
import Icon from '@/components/common/Icon.vue'
import type { IconName } from '@/components/common/icons'
import SupportAddress from '@/components/SupportAddress.vue'
import FeedbackModal from '@/components/help/FeedbackModal.vue'
import YourRequests from '@/components/help/YourRequests.vue'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { useGlobalSearch } from '@/composables/useGlobalSearch'
import { isHostedDeploymentRef } from '@nosdesk/core/services/instanceConfig'
import {
  feedbackService,
  type FeedbackKind,
  type OwnFeedback,
} from '@nosdesk/core/services/bugReportsService'

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
const hosted = isHostedDeploymentRef
const { openSearch } = useGlobalSearch()

/** Nosdesk's own guide, beside the workspace's pages. */
const NOSDESK_GUIDE_URL = 'https://nosdesk.com/docs'
/** What guaranteed support costs, linked from the terms line. */
const SUPPORT_PLANS_URL = 'https://nosdesk.com/pricing'
/** Self-hosted: Nosdesk's public issues, where the project's requests live. */
const NOSDESK_GITHUB_URL = 'https://github.com/Nosdesk/Nosdesk/issues'

// The page the person came to Help from: what a problem report is about.
// Captured once, before anything on this page moves the history along.
const cameFrom = (() => {
  const back = (window.history.state as { back?: unknown } | null)?.back
  return typeof back === 'string' ? back : ''
})()

// `/help-and-feedback/requests/:id`, the answer mail's link: that request.
const route = useRoute()
const focusId = computed(() => {
  const id = Number(route?.params?.id)
  return Number.isInteger(id) && id > 0 ? id : null
})

const MINE_KEY = ['feedback', 'mine'] as const
const mineQuery = useWorkspaceQuery({
  key: () => [...MINE_KEY],
  query: () => feedbackService.mine(),
})
const requests = computed<OwnFeedback[]>(() => mineQuery.data.value ?? [])
const loadError = computed(() => (mineQuery.error.value ? t('help-requests-error') : ''))

const queryCache = useWorkspaceQueryCache()
function onSent(request: OwnFeedback) {
  queryCache.setQueryData([...MINE_KEY], [request, ...requests.value.filter((r) => r.id !== request.id)])
}

const formKind = ref<FeedbackKind | null>(null)
function openForm(kind: FeedbackKind) {
  formKind.value = kind
}

interface Row {
  id: string
  icon: IconName
  title: string
  description: string
  action: () => void
}

const rows = computed<Row[]>(() => [
  {
    id: 'docs',
    icon: 'search',
    title: t('help-row-docs-title'),
    description: t('help-row-docs-description'),
    action: () => openSearch('documentation'),
  },
  {
    id: 'problem',
    icon: 'warning',
    title: t('help-row-problem-title'),
    description: t('help-row-problem-description'),
    action: () => openForm('problem'),
  },
  {
    id: 'feature',
    icon: 'lightning',
    title: t('help-row-feature-title'),
    description: t('help-row-feature-description'),
    action: () => openForm('feature'),
  },
  {
    id: 'help',
    icon: 'comment',
    title: t('help-row-help-title'),
    description: hosted.value ? t('help-row-help-description-hosted') : t('help-row-help-description-self-hosted'),
    action: () => openForm('help'),
  },
])
</script>

<template>
  <div class="flex-1">
    <div class="flex flex-col gap-4 px-4 sm:px-6 py-4 mx-auto w-full max-w-3xl">
      <header class="flex flex-col gap-1">
        <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ $t('help-page-title') }}</h1>
        <p class="text-secondary text-sm sm:text-base">{{ $t('help-page-description') }}</p>
      </header>

      <nav :aria-label="$t('help-page-title')" class="bg-surface border border-default rounded-xl overflow-hidden">
        <ul class="flex flex-col divide-y divide-default">
          <li v-for="row in rows" :key="row.id">
            <button
              type="button"
              class="w-full flex items-center gap-3 px-4 py-3 text-left hover:bg-surface-hover transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent"
              :data-testid="`help-row-${row.id}`"
              @click="row.action"
            >
              <Icon :name="row.icon" class="flex-shrink-0 text-secondary" />
              <span class="flex-1 min-w-0 flex flex-col gap-0.5">
                <span class="text-sm font-medium text-primary">{{ row.title }}</span>
                <span class="text-xs text-secondary">{{ row.description }}</span>
              </span>
              <Icon name="chevronRight" size="sm" class="flex-shrink-0 text-tertiary" />
            </button>
          </li>
          <li>
            <a
              :href="NOSDESK_GUIDE_URL"
              target="_blank"
              rel="noopener noreferrer"
              class="w-full flex items-center gap-3 px-4 py-3 hover:bg-surface-hover transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent"
            >
              <Icon name="book" class="flex-shrink-0 text-secondary" />
              <span class="flex-1 min-w-0 text-sm font-medium text-primary">{{ $t('help-row-guide-title') }}</span>
              <Icon name="openExternal" size="sm" class="flex-shrink-0 text-tertiary" />
            </a>
          </li>
          <li v-if="!hosted">
            <a
              :href="NOSDESK_GITHUB_URL"
              target="_blank"
              rel="noopener noreferrer"
              class="w-full flex items-center gap-3 px-4 py-3 hover:bg-surface-hover transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent"
              data-testid="help-row-github"
            >
              <Icon name="globe" class="flex-shrink-0 text-secondary" />
              <span class="flex-1 min-w-0 flex flex-col gap-0.5">
                <span class="text-sm font-medium text-primary">{{ $t('help-row-github-title') }}</span>
                <span class="text-xs text-secondary">{{ $t('help-row-github-description') }}</span>
              </span>
              <Icon name="openExternal" size="sm" class="flex-shrink-0 text-tertiary" />
            </a>
          </li>
        </ul>
      </nav>

      <!-- The terms, where the person decides whether to ask. -->
      <div v-if="hosted" class="flex flex-col gap-2 text-sm text-secondary" data-testid="help-terms">
        <p>
          {{ $t('help-terms') }}
          <a :href="SUPPORT_PLANS_URL" target="_blank" rel="noopener noreferrer" class="text-accent hover:underline">
            {{ $t('help-terms-link') }}
          </a>
        </p>
        <p class="flex flex-wrap items-center gap-x-1">
          {{ $t('help-account-questions') }}
          <SupportAddress />
        </p>
      </div>

      <YourRequests :requests="requests" :error="loadError" :focus-id="focusId" />
    </div>

    <FeedbackModal
      v-if="formKind"
      :is-open="formKind !== null"
      :kind="formKind"
      :page="cameFrom"
      @sent="onSent"
      @close="formKind = null"
    />
  </div>
</template>
