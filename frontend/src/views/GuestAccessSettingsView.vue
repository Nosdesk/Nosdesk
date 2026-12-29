<template>
  <div class="flex-1">
    <div class="flex flex-col gap-6 px-4 sm:px-6 py-4 mx-auto w-full max-w-6xl">
      <div class="flex flex-col gap-2">
        <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ $t('admin-guest-title') }}</h1>
        <p class="text-secondary">
          {{ $t('admin-guest-description') }}
        </p>
      </div>

      <AlertMessage v-if="errorMessage" type="error" :message="errorMessage" />

      <AlertMessage v-if="loadError && !settings" type="error" :message="loadError" />

      <!-- First-load skeleton: a couple of card shells mirroring the
           settings sections. Cold cache only; revisits seed the form
           from cache instantly and revalidate silently. -->
      <Skeleton
        v-if="isFirstLoad"
        :label="$t('admin-guest-loading')"
        class="flex flex-col gap-6"
      >
        <div
          v-for="n in 2"
          :key="n"
          class="bg-surface border border-default rounded-xl p-6 flex flex-col gap-4"
        >
          <SkeletonBar class="h-5 w-48 max-w-full" />
          <SkeletonBar class="h-4 w-full" />
          <SkeletonBar class="h-4 w-5/6" />
          <SkeletonBar class="h-4 w-2/3" />
        </div>
      </Skeleton>

      <div v-else-if="settings" class="flex flex-col gap-6">
        <!-- Feature toggles -->
        <div class="bg-surface border border-default rounded-xl p-6 hover:border-strong transition-colors flex flex-col gap-4">
          <h2 class="text-lg font-semibold text-primary">{{ $t('admin-guest-features-title') }}</h2>

          <div class="flex flex-col divide-y divide-default">
            <div
              v-for="toggle in toggles"
              :key="toggle.key"
              class="py-3 first:pt-0 last:pb-0"
              :data-setting-anchor="TOGGLE_ANCHORS[toggle.key]"
            >
              <ToggleSwitch
                :label="toggle.label"
                :description="toggle.description"
                :model-value="settings[toggle.key]"
                :disabled="toggle.requires !== undefined && !settings[toggle.requires]"
                @update:model-value="settings![toggle.key] = $event"
              />
            </div>
          </div>

          <!-- Organisation domains: one per line. The sign-in provider's
               domains count too and are edited on its own page. -->
          <div class="flex flex-col gap-2 pt-4 border-t border-default" data-setting-anchor="guest-org-domains">
            <label for="guest-organisation-domains" class="text-sm font-medium text-primary">
              {{ $t('admin-guest-org-domains-label') }}
            </label>
            <p id="guest-organisation-domains-description" class="text-sm text-secondary">
              {{ $t('admin-guest-org-domains-description') }}
            </p>
            <textarea
              id="guest-organisation-domains"
              v-model="domainsText"
              rows="3"
              spellcheck="false"
              autocapitalize="off"
              aria-describedby="guest-organisation-domains-description"
              :placeholder="$t('admin-guest-org-domains-placeholder')"
              class="w-full bg-surface-alt border border-default rounded-lg px-3 py-2.5 text-primary placeholder-tertiary focus:outline-none focus:ring-2 focus:ring-accent focus:border-transparent resize-y transition-colors"
            ></textarea>
            <p class="text-xs text-tertiary">
              {{ $t('admin-guest-org-domains-hint') }}
            </p>
            <p
              v-if="signInDomains.length > 0"
              data-test="sign-in-domains"
              class="text-xs text-tertiary"
            >
              {{ $t('admin-guest-org-domains-sign-in', { domains: signInDomains.join(', ') }) }}
            </p>
          </div>
        </div>

        <!-- Ticket submission settings -->
        <div class="bg-surface border border-default rounded-xl p-6 hover:border-strong transition-colors flex flex-col gap-6">
          <div class="flex flex-col gap-1">
            <h2 class="text-lg font-semibold text-primary">{{ $t('admin-guest-submissions-title') }}</h2>
            <p class="text-sm text-secondary">{{ $t('admin-guest-submissions-description') }}</p>
          </div>

          <ToggleSwitch
            :label="$t('admin-guest-toggle-email-verification-label')"
            :description="$t('admin-guest-toggle-email-verification-description')"
            :model-value="settings.guest_ticket_email_verification"
            @update:model-value="settings!.guest_ticket_email_verification = $event"
          />

          <ToggleSwitch
            :label="$t('admin-guest-toggle-attachments-label')"
            :description="$t('admin-guest-toggle-attachments-description')"
            :model-value="settings.guest_ticket_attachments_enabled"
            @update:model-value="settings!.guest_ticket_attachments_enabled = $event"
          />

          <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
            <!-- Default priority -->
            <div class="flex flex-col gap-2">
              <label id="guest-default-priority-label" class="text-sm font-medium text-primary">
                {{ $t('admin-guest-default-priority-label') }}
              </label>
              <BaseDropdown
                :model-value="priorityValue"
                :options="priorityOptions"
                aria-labelledby="guest-default-priority-label"
                @update:model-value="onPriorityChange"
              />
              <p class="text-xs text-tertiary">
                {{ $t('admin-guest-default-priority-hint') }}
              </p>
            </div>

            <!-- Intro message (full-width across both columns) -->
            <div class="flex flex-col gap-2 md:col-span-2">
              <label for="guest-intro-message" class="text-sm font-medium text-primary">
                {{ $t('admin-guest-intro-message-label') }}
                <span class="text-tertiary font-normal">{{ $t('admin-guest-intro-message-optional') }}</span>
              </label>
              <textarea
                id="guest-intro-message"
                v-model="introMessage"
                rows="3"
                maxlength="500"
                :placeholder="$t('admin-guest-intro-message-placeholder')"
                class="w-full bg-surface-alt border border-default rounded-lg px-3 py-2.5 text-primary placeholder-tertiary focus:outline-none focus:ring-2 focus:ring-accent focus:border-transparent resize-y transition-colors"
              ></textarea>
              <div class="flex items-center justify-between gap-2">
                <p class="text-xs text-tertiary">
                  {{ $t('admin-guest-intro-message-hint') }}
                </p>
                <p class="text-xs text-tertiary shrink-0">
                  {{ $t('admin-guest-intro-message-count', { count: introMessage.length }) }}
                </p>
              </div>
            </div>

            <!-- Rate limit -->
            <div class="flex flex-col gap-2">
              <FormNumber
                :model-value="settings.guest_ticket_rate_limit_per_hour"
                :label="`${$t('admin-guest-rate-limit-label')} (${$t('admin-guest-rate-limit-suffix')})`"
                :description="$t('admin-guest-rate-limit-hint')"
                :min="1"
                :max="1000"
                integer
                @update:model-value="setRateLimit"
              />
            </div>
          </div>

          <div class="flex items-center justify-end gap-4">
            <div v-if="dirty" class="flex items-center gap-1.5 text-xs text-tertiary">
              <span class="inline-block w-1.5 h-1.5 rounded-full bg-status-warning"></span>
              {{ $t('admin-guest-unsaved') }}
            </div>
            <Button
              @click="save"
              :disabled="!dirty"
              :loading="saving"
            >
              {{ saving ? $t('admin-guest-saving') : $t('admin-guest-save') }}
            </Button>
          </div>
        </div>
      </div>
    </div>

    <ConfirmModal
      :show="showLeaveConfirm"
      variant="warning"
      :title="$t('settings-unsaved-leave-title')"
      :message="$t('settings-unsaved-leave-message')"
      :confirm-label="$t('settings-unsaved-leave-confirm')"
      :cancel-label="$t('settings-unsaved-leave-cancel')"
      @confirm="confirmLeave"
      @close="cancelLeave"
    />
  </div>
</template>

<script setup lang="ts">
import Button from '@/components/common/Button.vue'
import { ref, computed, watch } from 'vue';
import { useFluent } from 'fluent-vue';
import { useQuery, useQueryCache } from '@pinia/colada';
import AlertMessage from '@/components/common/AlertMessage.vue';
import BaseDropdown, { type DropdownOption } from '@/components/common/BaseDropdown.vue';
import ConfirmModal from '@/components/common/ConfirmModal.vue';
import Skeleton from '@/components/common/Skeleton.vue';
import SkeletonBar from '@/components/common/SkeletonBar.vue';
import ToggleSwitch from '@/components/common/ToggleSwitch.vue';
import FormNumber from '@/components/common/FormNumber.vue';
import { useToastStore } from '@nosdesk/core/stores/toast';
import { PRIORITY_OPTIONS } from '@nosdesk/core/constants/ticketOptions';
import { useUnsavedChanges } from '@/composables/useUnsavedChanges';
import { useWorkspacePortal } from '@/composables/useWorkspacePortal';
import { errorStatus, extractErrorMessage } from '@/utils/errors';
import {
  adminGuestSettingsService,
  type AdminGuestSettings
} from '@nosdesk/core/services/publicService';

const fluent = useFluent();
const t = (key: string, args?: Record<string, string>) => fluent.$t(key, args);
const toast = useToastStore();

type ToggleKey =
  | 'guest_tickets_enabled'
  | 'guest_public_docs_enabled'
  | 'guest_kb_search_enabled'
  | 'guest_help_page_enabled'
  | 'portal_share_by_domain'
  | 'portal_share_staff_requests';

// Settings are fetched through Pinia Colada so a revisit renders the
// form instantly from cache and revalidates silently. The form seeds
// from the cached data (see the watch below) only while clean, so a
// background refetch never clobbers in-progress edits.
const GUEST_SETTINGS_KEY = ['guest-settings'] as const;
const queryCache = useQueryCache();
const settingsQuery = useQuery({
  key: GUEST_SETTINGS_KEY,
  query: () => adminGuestSettingsService.get(),
});
const isFirstLoad = computed(
  () => settingsQuery.status.value === 'pending' && settingsQuery.data.value === undefined,
);
const loadError = computed(() =>
  settingsQuery.error.value ? t('admin-guest-error-load') : '',
);

const saving = ref(false);
// `settings` is the editable working copy; `pristine` is the last
// saved/loaded baseline used for dirty-tracking.
const settings = ref<AdminGuestSettings | null>(null);
const pristine = ref<AdminGuestSettings | null>(null);
const errorMessage = ref('');

// Full portal URLs, since on hosted the portal is not this page's origin.
const { portalUrl } = useWorkspacePortal();

/** Where settings search lands on a toggle (`settingsIndex.ts`). */
const TOGGLE_ANCHORS: Partial<Record<ToggleKey, string>> = {
  guest_tickets_enabled: 'guest-request-form',
  guest_public_docs_enabled: 'guest-public-docs',
}

// `requires`: the toggle that must be on for this one to apply.
const toggles = computed<
  Array<{ key: ToggleKey; label: string; description: string; requires?: ToggleKey }>
>(() => [
  {
    key: 'guest_tickets_enabled',
    label: t('admin-guest-toggle-tickets-label'),
    description: t('admin-guest-toggle-tickets-description', { url: portalUrl('/submit-ticket') })
  },
  {
    key: 'guest_public_docs_enabled',
    label: t('admin-guest-toggle-public-docs-label'),
    description: t('admin-guest-toggle-public-docs-description', { url: portalUrl('/docs') })
  },
  {
    key: 'guest_kb_search_enabled',
    label: t('admin-guest-toggle-kb-search-label'),
    description: t('admin-guest-toggle-kb-search-description'),
    requires: 'guest_public_docs_enabled'
  },
  {
    key: 'guest_help_page_enabled',
    label: t('admin-guest-toggle-help-label'),
    description: t('admin-guest-toggle-help-description', { url: portalUrl('/help') })
  },
  {
    key: 'portal_share_by_domain',
    label: t('admin-guest-toggle-share-domain-label'),
    description: t('admin-guest-toggle-share-domain-description')
  },
  {
    key: 'portal_share_staff_requests',
    label: t('admin-guest-toggle-share-staff-label'),
    description: t('admin-guest-toggle-share-staff-description'),
    requires: 'portal_share_by_domain'
  }
]);

// Priority is set by admin policy, never by the submitter. Existing rows
// with a null priority fall back to 'medium' in the UI — the next save
// writes a real value through.
const DEFAULT_PRIORITY = 'medium';

const priorityOptions = computed<DropdownOption[]>(() =>
  PRIORITY_OPTIONS.map((o) => ({ value: o.value, label: t(o.labelKey) }))
);

const priorityValue = computed(
  () => settings.value?.guest_ticket_default_priority ?? DEFAULT_PRIORITY
);

// Empty is not a setting: the field keeps the last value.
function setRateLimit(value: number | null) {
  if (value !== null && settings.value) settings.value.guest_ticket_rate_limit_per_hour = value;
}

function onPriorityChange(value: string | string[]) {
  if (!settings.value || Array.isArray(value)) return;
  settings.value.guest_ticket_default_priority = value;
}

// Intro textarea writes through a local ref so the null ↔ "" conversion
// only happens at save time. An empty or whitespace-only string is sent
// as null so the frontend form doesn't render an empty callout.
const introMessage = computed<string>({
  get: () => settings.value?.guest_ticket_intro_message ?? '',
  set: (v) => {
    if (settings.value) settings.value.guest_ticket_intro_message = v;
  }
});

// Organisation domains are edited as text, one per line, in their own ref so
// typing a newline isn't undone by a round trip through the list. The server
// cleans the list (lowercase, no leading @, no duplicates) and refuses
// free-mail domains.
const domainsText = ref('');
// The text last put in the box from the server's list.
const loadedDomainsText = ref('');

// Put the server's list in the box. `always` after a save; otherwise only
// while the box still holds what was last loaded, so a background refetch
// never undoes typing (a trailing newline parses the same as none).
function seedDomains(list: string[] | undefined, always: boolean) {
  const text = (list ?? []).join('\n');
  if (always || domainsText.value === loadedDomainsText.value) domainsText.value = text;
  loadedDomainsText.value = text;
}

function parseDomains(text: string): string[] {
  return text
    .split(/[\s,;]+/)
    .map((d) => d.trim())
    .filter((d) => d.length > 0);
}

const signInDomains = computed(() => settings.value?.sign_in_domains ?? []);

const domainsDirty = computed(
  () =>
    JSON.stringify(parseDomains(domainsText.value)) !==
    JSON.stringify(pristine.value?.organisation_domains ?? []),
);

const dirty = computed(() => {
  if (!settings.value || !pristine.value) return false;
  return JSON.stringify(settings.value) !== JSON.stringify(pristine.value) || domainsDirty.value;
});

// Prompt before navigating away (or closing the tab) with unsaved edits.
const { showLeaveConfirm, confirmLeave, cancelLeave } = useUnsavedChanges(dirty);

// Seed the editable form from the cached query. Skip while dirty so a
// silent background revalidation never overwrites edits in progress.
watch(
  settingsQuery.data,
  (data) => {
    if (!data || dirty.value) return;
    settings.value = { ...data };
    pristine.value = { ...data };
    seedDomains(data.organisation_domains, false);
  },
  { immediate: true },
);

async function save() {
  if (!settings.value) return;
  saving.value = true;
  errorMessage.value = '';
  try {
    const data = await adminGuestSettingsService.update({
      guest_tickets_enabled: settings.value.guest_tickets_enabled,
      guest_public_docs_enabled: settings.value.guest_public_docs_enabled,
      guest_kb_search_enabled: settings.value.guest_kb_search_enabled,
      guest_help_page_enabled: settings.value.guest_help_page_enabled,
      guest_ticket_default_priority: settings.value.guest_ticket_default_priority,
      guest_ticket_rate_limit_per_hour: settings.value.guest_ticket_rate_limit_per_hour,
      guest_ticket_email_verification: settings.value.guest_ticket_email_verification,
      guest_ticket_attachments_enabled: settings.value.guest_ticket_attachments_enabled,
      guest_ticket_intro_message:
        (settings.value.guest_ticket_intro_message ?? '').trim() || null,
      portal_share_by_domain: settings.value.portal_share_by_domain,
      portal_share_staff_requests: settings.value.portal_share_staff_requests,
      // Only when edited: a stored list the server would now refuse (from an
      // import) mustn't block saving the other settings.
      ...(domainsDirty.value ? { organisation_domains: parseDomains(domainsText.value) } : {})
    });
    settings.value = data;
    pristine.value = { ...data };
    seedDomains(data.organisation_domains, true);
    // Keep the cache in lockstep so a later revisit shows the saved
    // values without a network round-trip.
    queryCache.setQueryData(GUEST_SETTINGS_KEY, data);
    // What the portal offers changed; links elsewhere read it from here.
    void queryCache.invalidateQueries({ key: ['workspace-portal'] });
    toast.success(t('admin-guest-saved'));
  } catch (error) {
    // A refused value (a domain, say) comes back as a 400 saying which and
    // why; anything else gets the localized message.
    errorMessage.value =
      errorStatus(error) === 400
        ? extractErrorMessage(error, t('admin-guest-error-save'))
        : t('admin-guest-error-save');
  } finally {
    saving.value = false;
  }
}

watch(
  () => settings.value?.guest_public_docs_enabled,
  (v) => {
    if (!v && settings.value?.guest_kb_search_enabled) {
      settings.value.guest_kb_search_enabled = false;
    }
  }
);
</script>
