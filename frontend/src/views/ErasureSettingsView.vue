<script setup lang="ts">
/**
 * Erasures: the people this workspace erased, newest first, each with its
 * certificate (what went, what stays unlinked and why, what an erasure
 * can't reach), and what an erasure does with the tickets a person
 * requested. The certificate names nobody.
 */
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'

import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import UserAvatar from '@/components/UserAvatar.vue'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { formatDateTime } from '@nosdesk/core/utils/dateUtils'
import { extractErrorMessage } from '@/utils/errors'
import {
  personErasureService,
  type CertificateLine,
  type ErasureRecord,
  type RequestedTicketsChoice,
} from '@nosdesk/core/services/personErasureService'

const { $t: t } = useFluent()
const toast = useToastStore()
const queryCache = useWorkspaceQueryCache()

const SETTINGS_KEY = ['erasure-settings']
const LIST_KEY = ['erasures']
const settings = useWorkspaceQuery({ key: SETTINGS_KEY, query: () => personErasureService.getSettings() })
const erasures = useWorkspaceQuery({ key: LIST_KEY, query: () => personErasureService.list() })

const requestedTickets = ref<RequestedTicketsChoice>('keep')
watch(
  () => settings.data.value,
  (s) => {
    if (s) requestedTickets.value = s.requested_tickets
  },
  { immediate: true },
)
const ticketOptions = computed(() => [
  { value: 'keep' as const, label: t('erasures-settings-tickets-keep') },
  { value: 'delete' as const, label: t('erasures-settings-tickets-delete') },
])

const saving = ref(false)
const error = ref('')
async function save(): Promise<void> {
  saving.value = true
  error.value = ''
  try {
    await personErasureService.saveSettings({ requested_tickets: requestedTickets.value })
    await queryCache.invalidateQueries({ key: SETTINGS_KEY })
    toast.success(t('erasures-settings-saved'))
  } catch (e) {
    error.value = extractErrorMessage(e, t('erasures-settings-save-failed'))
  } finally {
    saving.value = false
  }
}

const open = ref<number | null>(null)
function toggle(record: ErasureRecord): void {
  open.value = open.value === record.id ? null : record.id
}

/** A certificate line as copy: the item and its count, then why it stays. */
function lineText(line: CertificateLine): string {
  const item = t(`erasures-item-${line.item.replaceAll('_', '-')}`, { count: line.count })
  return line.reason ? `${item}: ${t(`erasures-reason-${line.reason.replaceAll('_', '-')}`)}` : item
}
/** Lines worth showing: a count of nothing says nothing. */
function shown(lines: CertificateLine[]): CertificateLine[] {
  return lines.filter((l) => l.count > 0 || l.reason === 'not_yet_reached')
}
/** What a later version of erasure removes: kept for now, not for good. */
function notYet(record: ErasureRecord): CertificateLine[] {
  return record.certificate.kept.filter((l) => l.reason === 'not_yet_reached')
}
function kept(record: ErasureRecord): CertificateLine[] {
  return shown(record.certificate.kept.filter((l) => l.reason !== 'not_yet_reached'))
}
function itemText(line: CertificateLine): string {
  return t(`erasures-item-${line.item.replaceAll('_', '-')}`, { count: line.count })
}
function notReachedText(item: string): string {
  return t(`erasures-not-reached-${item.replaceAll('_', '-')}`)
}
</script>

<template>
  <div class="flex-1">
    <div class="flex flex-col gap-6 px-4 sm:px-6 py-4 mx-auto w-full max-w-3xl">
      <div class="flex flex-col gap-2">
        <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ t('erasures-title') }}</h1>
        <p class="text-secondary">{{ t('erasures-description') }}</p>
      </div>

      <AlertMessage v-if="error" type="error" :message="error" />

      <form
        v-if="settings.data.value"
        class="flex flex-col gap-4 bg-surface border border-default rounded-xl p-6"
        data-setting-anchor="erasures-tickets"
        @submit.prevent="save"
      >
        <div class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ t('erasures-settings-tickets-label') }}</span>
          <SegmentedControl
            v-model="requestedTickets"
            class="self-start"
            :options="ticketOptions"
            :aria-label="t('erasures-settings-tickets-label')"
          />
          <p class="text-xs text-secondary">
            {{ requestedTickets === 'delete' ? t('erasures-settings-tickets-delete-hint') : t('erasures-settings-tickets-keep-hint') }}
          </p>
        </div>
        <div class="flex">
          <Button type="submit" class="ml-auto" :loading="saving">{{ t('erasures-settings-save') }}</Button>
        </div>
      </form>

      <div class="flex flex-col gap-2" data-setting-anchor="erasures-list">
        <h2 class="text-base font-semibold text-primary">{{ t('erasures-list-title') }}</h2>
        <p v-if="erasures.data.value && erasures.data.value.length === 0" class="text-sm text-secondary">
          {{ t('erasures-list-empty') }}
        </p>
        <ul v-else class="flex flex-col bg-surface border border-default rounded-xl divide-y divide-default overflow-hidden">
          <li v-for="record in erasures.data.value ?? []" :key="record.id" class="flex flex-col">
            <button
              type="button"
              class="flex items-center gap-3 px-4 py-3 text-left hover:bg-surface-hover"
              :aria-expanded="open === record.id"
              @click="toggle(record)"
            >
              <span class="text-sm text-primary">{{ formatDateTime(record.erased_at) }}</span>
              <span class="flex items-center gap-2 text-sm text-secondary min-w-0">
                <UserAvatar
                  v-if="record.actor_uuid"
                  :uuid="record.actor_uuid"
                  size="xs"
                  :clickable="false"
                  name-class="text-sm text-secondary"
                />
                <span v-else>{{ t('erasures-actor-retention') }}</span>
              </span>
              <span class="ml-auto text-sm text-tertiary">{{ t('erasures-certificate') }}</span>
            </button>
            <div v-if="open === record.id" class="flex flex-col gap-3 px-4 pt-3 pb-4 text-sm">
              <div class="flex flex-col gap-1">
                <span class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ t('erasures-certificate-erased') }}</span>
                <ul class="list-disc list-inside text-secondary">
                  <li v-for="line in shown(record.certificate.erased)" :key="line.item">{{ lineText(line) }}</li>
                </ul>
              </div>
              <div v-if="kept(record).length" class="flex flex-col gap-1">
                <span class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ t('erasures-certificate-kept') }}</span>
                <ul class="list-disc list-inside text-secondary">
                  <li v-for="line in kept(record)" :key="line.item">{{ lineText(line) }}</li>
                </ul>
              </div>
              <div v-if="notYet(record).length" class="flex flex-col gap-1">
                <span class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ t('erasures-certificate-not-yet') }}</span>
                <p class="text-secondary">{{ t('erasures-certificate-not-yet-hint') }}</p>
                <ul class="list-disc list-inside text-secondary">
                  <li v-for="line in notYet(record)" :key="line.item">{{ itemText(line) }}</li>
                </ul>
              </div>
              <div class="flex flex-col gap-1">
                <span class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ t('erasures-certificate-not-reached') }}</span>
                <ul class="list-disc list-inside text-secondary">
                  <li v-for="item in record.certificate.not_reached" :key="item">{{ notReachedText(item) }}</li>
                </ul>
              </div>
            </div>
          </li>
        </ul>
      </div>
    </div>
  </div>
</template>
