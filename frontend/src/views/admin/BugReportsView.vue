<script setup lang="ts">
/**
 * The platform operator's list of what people send from the Help page:
 * problem reports, feature requests and requests for help, newest first
 * across every workspace. Each can be answered here: its state, an answer,
 * a link and a release, which the sender sees in Your requests and gets by
 * email. Requests are also pushed to NOSDESK_OPS_EMAIL when that is set.
 *
 * Self-hosted, a feature request can be passed on to Nosdesk: "Send to
 * Nosdesk" opens a new public GitHub issue in the browser, prefilled with
 * the request's words and the version. The admin posts it under their own
 * account; this server sends nothing.
 */
import { computed, ref } from 'vue';
import { useFluent } from 'fluent-vue';

import {
  bugReportsService,
  type BugReportRow,
  type FeedbackState,
} from '@nosdesk/core/services/bugReportsService';
import { getServerVersion, isHostedDeploymentRef } from '@nosdesk/core/services/instanceConfig';
import { formatDateTime } from '@nosdesk/core/utils/dateUtils';
import { useAuthStore } from '@/stores/auth';
import { useQuery, useQueryCache } from '@pinia/colada';
import { PLATFORM_FEEDBACK_KEY } from '@/stores/accountQueryKeys';
import EmptyState from '@/components/common/EmptyState.vue';
import AlertMessage from '@/components/common/AlertMessage.vue';
import Button from '@/components/common/Button.vue';
import Icon from '@/components/common/Icon.vue';
import StatusPill from '@/components/common/StatusPill.vue';
import SegmentedControl from '@/components/common/SegmentedControl.vue';
import AnswerFeedbackModal from '@/components/help/AnswerFeedbackModal.vue';
import { feedbackStateLabel, feedbackStateTone } from '@/components/help/feedbackState';
import { feedbackIssueUrl } from '@/utils/feedbackIssue';

const fluent = useFluent();
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args);

const authStore = useAuthStore();
const hosted = isHostedDeploymentRef;

type Filter = 'all' | 'received';
const filter = ref<Filter>('all');
const filterOptions = computed(() => [
  { value: 'all' as const, label: t('admin-bug-reports-filter-all') },
  { value: 'received' as const, label: t('admin-bug-reports-filter-unread') },
]);

// Backend gates with require_platform_admin; skip the call for anyone else and
// show the forbidden notice instead of a 403 error flash.
// Platform-wide, so a workspace switch keeps it rather than refetching.
const query = useQuery({
  key: () => [...PLATFORM_FEEDBACK_KEY, filter.value],
  query: () =>
    bugReportsService.list({
      limit: 50,
      state: filter.value === 'received' ? ('received' as FeedbackState) : undefined,
    }),
  enabled: computed(() => authStore.isPlatformAdmin),
});
const rows = computed<BugReportRow[]>(() => query.data.value ?? []);
const loadError = computed(() => {
  const e = query.error.value;
  if (!e) return '';
  return e instanceof Error ? e.message : t('admin-bug-reports-error-load');
});

const queryCache = useQueryCache();
const answering = ref<BugReportRow | null>(null);
function onSaved() {
  queryCache.invalidateQueries({ key: [...PLATFORM_FEEDBACK_KEY] });
}

function shortId(uuid: string | null): string {
  return uuid ? uuid.slice(0, 8) : t('admin-bug-reports-anonymous');
}

function issueUrl(row: BugReportRow): string {
  return feedbackIssueUrl({ body: row.description, query: row.query }, getServerVersion());
}
</script>

<template>
  <div class="flex-1">
    <div class="flex flex-col gap-6 px-4 sm:px-6 py-4 mx-auto w-full max-w-6xl">
      <div class="flex flex-col gap-2">
        <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ t('admin-bug-reports-title') }}</h1>
        <p class="text-secondary">{{ t('admin-bug-reports-description') }}</p>
      </div>

      <AlertMessage
        v-if="!authStore.isPlatformAdmin"
        type="error"
        :message="t('admin-bug-reports-forbidden')"
      />

      <template v-else>
        <SegmentedControl
          v-model="filter"
          :options="filterOptions"
          :aria-label="t('admin-bug-reports-filter-label')"
          data-setting-anchor="bug-reports-filter"
          class="self-start"
        />

        <AlertMessage v-if="loadError && rows.length === 0" type="error" :message="loadError" />

        <EmptyState
          v-if="rows.length === 0"
          icon="document"
          :title="t('admin-bug-reports-empty-title')"
          :description="t('admin-bug-reports-empty-description')"
        />

        <ul v-else class="flex flex-col divide-y divide-default border border-default rounded-xl bg-surface">
          <li
            v-for="row in rows"
            :key="row.id"
            class="flex flex-col gap-2 px-4 py-3"
            data-testid="admin-feedback-row"
          >
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-sm font-medium text-primary">{{ t(`help-kind-${row.kind}`) }}</span>
              <StatusPill
                :label="feedbackStateLabel(t, row.state, row.release_version)"
                :tone="feedbackStateTone(row.state)"
                size="xs"
              />
              <span class="ml-auto text-xs text-tertiary whitespace-nowrap">{{ formatDateTime(row.received_at) }}</span>
            </div>
            <p class="text-sm text-primary whitespace-pre-line break-words line-clamp-4" :title="row.description">
              {{ row.description }}
            </p>
            <p v-if="row.query" class="text-xs text-tertiary">
              {{ t('help-requests-searched', { query: row.query }) }}
            </p>
            <p v-if="row.answer" class="text-xs text-secondary whitespace-pre-line line-clamp-2">
              {{ t('admin-bug-reports-answered', { answer: row.answer }) }}
            </p>
            <div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-tertiary">
              <span>{{ t('admin-bug-reports-workspace', { id: row.workspace_id }) }}</span>
              <span class="font-mono" :title="row.user_uuid ?? ''">{{ shortId(row.user_uuid) }}</span>
              <span v-if="row.url" class="truncate max-w-xs" :title="row.url">{{ row.url }}</span>
              <span class="font-mono">{{ row.build_sha.slice(0, 12) }}</span>
            </div>
            <div class="flex flex-wrap items-center gap-3">
              <Button size="sm" variant="secondary" @click="answering = row">
                {{ t('admin-bug-reports-answer') }}
              </Button>
              <a
                v-if="!hosted && row.kind === 'feature'"
                :href="issueUrl(row)"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center gap-1 text-xs font-medium text-accent hover:underline"
                data-testid="send-to-nosdesk"
              >
                {{ t('admin-bug-reports-send-to-nosdesk') }}
                <Icon name="openExternal" size="xs" />
              </a>
            </div>
          </li>
        </ul>
        <p v-if="!hosted && rows.some((r) => r.kind === 'feature')" class="text-xs text-tertiary">
          {{ t('admin-bug-reports-send-to-nosdesk-hint') }}
        </p>
      </template>
    </div>

    <AnswerFeedbackModal
      v-if="answering"
      :is-open="answering !== null"
      :request="answering"
      @saved="onSaved"
      @close="answering = null"
    />
  </div>
</template>
