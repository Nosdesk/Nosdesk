<script setup lang="ts">
/**
 * Admin list of the workspace's rules, filtered by state (and by trigger
 * when more than one kind is in use), with edit, go live / pause and
 * archive. Reads use Pinia Colada so navigating away and back renders
 * instantly from cache and revalidates in the background.
 *
 * Cross-link to the activity tab via the `/admin/rules/activity`
 * route; the editor lives at `/admin/rules/:id` (Wave 7).
 */
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { useFluent } from 'fluent-vue';
import { useQuery, useQueryCache } from '@pinia/colada';
import { formatRelativeTime } from '@nosdesk/core/utils/dateUtils';

import AlertMessage from '@/components/common/AlertMessage.vue';
import BaseDropdown from '@/components/common/BaseDropdown.vue';
import Button from '@/components/common/Button.vue';
import IconButton from '@/components/common/IconButton.vue';
import ConfirmModal from '@/components/common/ConfirmModal.vue';
import EmptyState from '@/components/common/EmptyState.vue';
import SearchInput from '@/components/common/SearchInput.vue';
import StatusPill from '@/components/common/StatusPill.vue';
import StarterRulesDialog from '@/components/admin/rules/StarterRulesDialog.vue';
import { EVENT_RULES_RUN, promoteControls } from '@/components/admin/rules/eventRuleGate';
import { elapsedSummary, readTriggerConfig } from '@/components/admin/rules/triggerConfig';
import type { StatusPillTone } from '@/components/common/statusPillTone';
import Skeleton from '@/components/common/Skeleton.vue';
import SkeletonBar from '@/components/common/SkeletonBar.vue';
import rulesService from '@nosdesk/core/services/rulesService';
import { useToastStore } from '@nosdesk/core/stores/toast';
import { extractErrorMessage } from '@/utils/errors';
import type { Rule, RuleState, RuleTriggerKind } from '@nosdesk/core/types/rule';

const fluent = useFluent();
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args);
const router = useRouter();
const toast = useToastStore();

/** Pinia Colada key, under the `['rules']` prefix the editor invalidates on
 *  save. Archived rules are included so the Archived filter can list them;
 *  the activity view reads the same list. */
const RULES_KEY = ['rules', 'with-archived'] as const;
const queryCache = useQueryCache();
const rulesQuery = useQuery({
  key: RULES_KEY,
  query: () => rulesService.list({ include_archived: true }),
});

/** Archiving from this list stamps only archived_at, so either marks it. */
const isArchived = (r: Rule) => r.archived_at != null || r.state === 'archived';

const allRules = computed<Rule[]>(() =>
  Array.isArray(rulesQuery.data.value) ? rulesQuery.data.value : [],
);
/** The rules in use: everything except archived ones. */
const rules = computed<Rule[]>(() => allRules.value.filter((r) => !isArchived(r)));
const isFirstLoad = computed(
  () => rulesQuery.status.value === 'pending' && rulesQuery.data.value === undefined,
);
const loadError = computed(() =>
  rulesQuery.error.value ? t('admin-rules-error-load') : '',
);

const search = ref('');
const triggerFilter = ref<RuleTriggerKind | 'all'>('all');
const stateFilter = ref<RuleState | 'all'>('all');

// Archived rules show only under the Archived filter.
const filtered = computed<Rule[]>(() => {
  const term = search.value.trim().toLowerCase();
  const showArchived = stateFilter.value === 'archived';
  return allRules.value.filter((r) => {
    if (isArchived(r) !== showArchived) {
      return false;
    }
    if (triggerFilter.value !== 'all' && r.trigger_kind !== triggerFilter.value) {
      return false;
    }
    if (!showArchived && stateFilter.value !== 'all' && r.state !== stateFilter.value) {
      return false;
    }
    if (term && !r.name.toLowerCase().includes(term)) {
      return false;
    }
    return true;
  });
});

function formatLastFired(value: string | null): string {
  if (!value) return t('admin-rules-last-fired-never');
  return formatRelativeTime(value);
}

function triggerLabel(kind: RuleTriggerKind): string {
  return t(`admin-rules-trigger-${kind.replace(/_/g, '-')}`);
}

/** A time-elapsed rule says when it runs, under its trigger. */
function triggerDetail(rule: Rule): string | null {
  return rule.trigger_kind === 'time_elapsed' ? elapsedSummary(t, readTriggerConfig(rule.trigger_config)) : null;
}

function stateLabel(state: RuleState): string {
  return t(`admin-rules-state-${state.replace(/_/g, '-')}`);
}

function stateTone(state: RuleState): StatusPillTone {
  if (state === 'live') return 'positive';
  if (state === 'paused') return 'caution';
  if (state === 'dry_run') return 'info';
  return 'neutral';
}

// The trigger filter appears once rules with more than one trigger exist.
const triggerKindsInUse = computed(() => [...new Set(rules.value.map((r) => r.trigger_kind))]);
const triggerFilterOptions = computed(() => [
  { value: 'all', label: t('admin-rules-filter-trigger-all') },
  ...triggerKindsInUse.value.map((kind) => ({ value: kind, label: triggerLabel(kind) })),
]);
const stateFilterOptions = computed(() => [
  { value: 'all', label: t('admin-rules-filter-state-all') },
  { value: 'draft', label: stateLabel('draft') },
  { value: 'dry_run', label: stateLabel('dry_run') },
  { value: 'live', label: stateLabel('live') },
  { value: 'paused', label: stateLabel('paused') },
  { value: 'archived', label: stateLabel('archived') },
]);

const errorMessage = ref('');
const archiveTarget = ref<Rule | null>(null);
const startersOpen = ref(false);

async function openEdit(rule: Rule): Promise<void> {
  await router.push({ name: 'admin-rules-edit', params: { id: rule.id } });
}

function openCreate(): void {
  router.push({ name: 'admin-rules-new' });
}

function openActivity(): void {
  router.push({ name: 'admin-rules-activity' });
}

function openConflicts(): void {
  router.push({ name: 'admin-rules-conflicts' });
}

async function archive(rule: Rule): Promise<void> {
  errorMessage.value = '';
  try {
    await rulesService.archive(rule.id);
    await queryCache.invalidateQueries({ key: RULES_KEY });
    toast.success(t('admin-rules-toast-archived', { name: rule.name }));
  } catch (err) {
    errorMessage.value = extractErrorMessage(err, t('admin-rules-error-archive'));
  }
  archiveTarget.value = null;
}

// Agents can apply a manual rule only while it's live; pausing takes it out
// of their Actions list. An event rule goes live from its dry run here;
// skipping the dry run takes the editor's confirmation.
const canGoLive = (rule: Rule) => {
  const controls = promoteControls(rule.trigger_kind, rule.state, EVENT_RULES_RUN);
  return controls.goLive && !controls.goLiveNeedsCheck;
};
const canPause = (rule: Rule) => promoteControls(rule.trigger_kind, rule.state, EVENT_RULES_RUN).pause;

// A restored rule comes back as a draft.
async function restore(rule: Rule): Promise<void> {
  errorMessage.value = '';
  try {
    await rulesService.restore(rule.id);
    await queryCache.invalidateQueries({ key: RULES_KEY });
    toast.success(t('admin-rules-toast-restored', { name: rule.name }));
  } catch (err) {
    errorMessage.value = extractErrorMessage(err, t('admin-rules-error-restore'));
  }
}

async function setLive(rule: Rule, live: boolean): Promise<void> {
  errorMessage.value = '';
  try {
    await rulesService.transitionState(rule.id, { state: live ? 'live' : 'paused' });
    await queryCache.invalidateQueries({ key: RULES_KEY });
    toast.success(t(live ? 'admin-rules-toast-live' : 'admin-rules-toast-paused', { name: rule.name }));
  } catch (err) {
    errorMessage.value = extractErrorMessage(err, t('admin-rules-error-transition'));
  }
}
</script>

<template>
  <div class="flex-1">
    <div class="flex flex-col gap-4 px-4 sm:px-6 py-4 mx-auto w-full max-w-8xl">
      <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div class="flex flex-col gap-1 min-w-0">
          <h1 class="text-xl sm:text-2xl font-bold text-primary">
            {{ t('admin-rules-title') }}
          </h1>
          <p class="text-secondary text-sm sm:text-base max-w-2xl">
            {{ t('admin-rules-help-intro') }}
          </p>
        </div>
        <div class="flex flex-wrap items-center gap-2 self-start sm:self-auto">
          <Button variant="secondary" size="sm" data-setting-anchor="rules-activity" @click="openActivity" icon="history">
            <span>{{ t('admin-rules-activity-cta') }}</span>
          </Button>
          <Button variant="secondary" size="sm" @click="openConflicts" icon="warning">
            <span>{{ t('admin-rules-conflicts-cta') }}</span>
          </Button>
          <Button variant="secondary" size="sm" data-setting-anchor="rules-starters" @click="startersOpen = true" icon="book">
            <span>{{ t('admin-rules-starters-cta') }}</span>
          </Button>
          <Button variant="primary" size="sm" data-setting-anchor="rules-new" @click="openCreate" icon="add">
            <span>{{ t('admin-rules-new-cta') }}</span>
          </Button>
        </div>
      </div>

      <AlertMessage v-if="loadError" type="error" :message="loadError" />
      <AlertMessage v-if="errorMessage" type="error" :message="errorMessage" />

      <div class="flex flex-wrap items-center gap-3">
        <SearchInput
          v-model="search"
          :placeholder="t('admin-rules-search-placeholder')"
          class="flex-1 min-w-[12rem]"
        />
        <BaseDropdown
          v-if="triggerKindsInUse.length > 1"
          :model-value="triggerFilter"
          :options="triggerFilterOptions"
          size="sm"
          @update:model-value="triggerFilter = String($event) as RuleTriggerKind | 'all'"
        />
        <BaseDropdown
          :model-value="stateFilter"
          :options="stateFilterOptions"
          size="sm"
          @update:model-value="stateFilter = String($event) as RuleState | 'all'"
        />
      </div>

      <Skeleton v-if="isFirstLoad" class="flex flex-col gap-2">
        <SkeletonBar v-for="i in 6" :key="i" class="h-10 w-full" />
      </Skeleton>

      <EmptyState
        v-else-if="filtered.length === 0 && stateFilter === 'archived'"
        :title="t('admin-rules-empty-archived')"
      />

      <EmptyState
        v-else-if="filtered.length === 0"
        :title="t('admin-rules-empty-title')"
        :hint="t('admin-rules-empty-hint')"
      >
        <div class="flex flex-wrap items-center justify-center gap-2">
          <Button variant="primary" icon="book" @click="startersOpen = true">
            {{ t('admin-rules-starters-cta') }}
          </Button>
          <Button variant="secondary" icon="add" @click="openCreate">
            {{ t('admin-rules-new-cta') }}
          </Button>
        </div>
      </EmptyState>

      <table v-else class="w-full text-sm">
        <thead>
          <tr class="border-b border-default text-left text-secondary">
            <th class="py-2 font-medium">{{ t('admin-rules-col-name') }}</th>
            <th class="py-2 font-medium">{{ t('admin-rules-col-trigger') }}</th>
            <th class="py-2 font-medium">{{ t('admin-rules-col-state') }}</th>
            <th class="py-2 font-medium">{{ t('admin-rules-col-last-fired') }}</th>
            <th class="py-2 font-medium text-right">{{ t('admin-rules-col-fire-count') }}</th>
            <th class="py-2 font-medium"></th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="rule in filtered"
            :key="rule.id"
            class="border-b border-subtle hover:bg-surface-hover cursor-pointer"
            @click="openEdit(rule)"
          >
            <td class="py-2">
              <div class="font-medium">{{ rule.name }}</div>
              <div v-if="rule.description" class="text-xs text-secondary truncate max-w-md">
                {{ rule.description }}
              </div>
            </td>
            <td class="py-2 text-secondary">
              <div class="flex flex-col gap-0.5">
                <span>{{ triggerLabel(rule.trigger_kind) }}</span>
                <span v-if="triggerDetail(rule)" class="text-xs max-w-xs" data-test="trigger-detail">
                  {{ triggerDetail(rule) }}
                </span>
              </div>
            </td>
            <td class="py-2">
              <StatusPill
                :label="stateLabel(isArchived(rule) ? 'archived' : rule.state)"
                :tone="isArchived(rule) ? 'neutral' : stateTone(rule.state)"
              />
            </td>
            <td class="py-2 text-secondary">{{ formatLastFired(rule.last_fired_at) }}</td>
            <td class="py-2 text-right tabular-nums">{{ rule.fire_count }}</td>
            <td class="py-2 text-right" @click.stop>
              <div class="flex items-center justify-end gap-2">
                <Button
                  v-if="isArchived(rule)"
                  variant="secondary"
                  size="sm"
                  icon="restore"
                  @click="restore(rule)"
                >
                  {{ t('admin-rules-restore') }}
                </Button>
                <template v-else>
                  <Button
                    v-if="canPause(rule)"
                    variant="secondary"
                    size="sm"
                    icon="pause"
                    @click="setLive(rule, false)"
                  >
                    {{ t('admin-rules-pause') }}
                  </Button>
                  <Button
                    v-else-if="canGoLive(rule)"
                    variant="secondary"
                    size="sm"
                    icon="play"
                    @click="setLive(rule, true)"
                  >
                    {{ t('admin-rules-go-live') }}
                  </Button>
                  <IconButton
                    size="sm"
                    icon="archive"
                    :label="t('admin-rules-action-archive-tooltip')"
                    @click="archiveTarget = rule"
                  />
                </template>
              </div>
            </td>
          </tr>
        </tbody>
      </table>

      <StarterRulesDialog :show="startersOpen" :rules="rules" @close="startersOpen = false" />

      <ConfirmModal
        :show="archiveTarget !== null"
        :title="t('admin-rules-archive-confirm-title')"
        :message="archiveTarget ? t('admin-rules-archive-confirm-body', { name: archiveTarget.name }) : ''"
        :confirm-label="t('admin-rules-archive-confirm-button')"
        variant="warning"
        @confirm="archiveTarget && archive(archiveTarget)"
        @cancel="archiveTarget = null"
      />
    </div>
  </div>
</template>
