<script setup lang="ts">
/**
 * Regional settings: the workspace's time zone, country, language and
 * currency, each with what it affects here beside it. A workspace nobody has
 * saved says so in one line above the rows; saving, changed or not, confirms
 * the values and the line goes.
 */
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { RouterLink } from 'vue-router'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { regionalService, type RegionalSettings } from '@nosdesk/core/services/regionalService'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { useAuthStore } from '@/stores/auth'
import { extractErrorMessage } from '@/utils/errors'
import SectionCard from '@/components/common/SectionCard.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import RegionalRows from '@/components/admin/regional/RegionalRows.vue'
import ExchangeRatesCard from '@/components/admin/regional/ExchangeRatesCard.vue'
import type { ExchangeRatesState } from '@nosdesk/core/services/exchangeRatesService'
import { draftFromSettings, updateFromDraft, type RegionalDraft } from '@/components/admin/regional/regionalDraft'

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
const toast = useToastStore()

const REGIONAL_KEY = ['admin', 'regional'] as const
const queryCache = useWorkspaceQueryCache()
const regionalQuery = useWorkspaceQuery({
  key: REGIONAL_KEY,
  query: () => regionalService.get(),
})
const settings = computed(() => regionalQuery.data.value ?? null)

const draft = ref<RegionalDraft | null>(null)
// The rows start from the settings as read, and again after a save; an edit
// in progress is not replaced by a background refetch.
watch(
  settings,
  (s) => {
    if (s && !draft.value) draft.value = draftFromSettings(s)
  },
  { immediate: true },
)

/** Exchange rates save on their own; keep the cached settings in step. */
function setRates(next: ExchangeRatesState): void {
  if (settings.value) queryCache.setQueryData(REGIONAL_KEY, { ...settings.value, exchange_rates: next })
}

const neverSet = computed(() => settings.value != null && settings.value.confirmed_at == null)
const saving = ref(false)

async function save(): Promise<void> {
  if (!draft.value) return
  saving.value = true
  try {
    const before = settings.value
    const saved: RegionalSettings = await regionalService.save(updateFromDraft(draft.value))
    queryCache.setQueryData(REGIONAL_KEY, saved)
    // Dates and wording here follow the workspace's zone and language for
    // anyone who hasn't chosen their own; read them again.
    if (saved.time_zone !== before?.time_zone || saved.language !== before?.language) {
      void useAuthStore().fetchUserData({ force: true }).catch(() => {})
    }
    draft.value = draftFromSettings(saved)
    toast.success(t('admin-regional-saved'))
  } catch (err) {
    toast.error(extractErrorMessage(err, t('admin-regional-save-error')))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div class="flex-1">
    <div class="flex flex-col gap-6 px-4 sm:px-6 py-4 mx-auto w-full max-w-3xl">
      <div class="flex flex-col gap-2">
        <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ $t('admin-regional-title') }}</h1>
        <p class="text-secondary">{{ $t('admin-regional-description') }}</p>
      </div>

      <AlertMessage
        v-if="regionalQuery.error.value && !settings"
        type="error"
        :message="$t('admin-regional-load-error')"
      />

      <SectionCard v-if="settings && draft" content-padding="p-4 sm:p-5" data-setting-anchor="regional-defaults">
        <template #title>{{ $t('admin-regional-heading') }}</template>
        <div class="flex flex-col gap-4">
          <p v-if="neverSet" class="text-sm text-secondary" data-test="regional-never-set">
            {{ $t('admin-regional-never-set') }}
          </p>

          <RegionalRows
            v-model="draft"
            :options="settings.options"
            :disabled="saving"
          >
            <template #effect="{ row }">
              <div v-if="row === 'timeZone'" class="flex flex-col gap-1 text-xs text-secondary">
                <p data-test="regional-effect-time-zone">
                  {{ $t('admin-regional-effect-time-zone', { count: settings.effects.open_bare_due_dates }) }}
                </p>
                <p v-if="settings.effects.sla_calendar" data-test="regional-effect-sla">
                  {{
                    $t('admin-regional-effect-sla', {
                      name: settings.effects.sla_calendar.name,
                      zone: settings.effects.sla_calendar.time_zone,
                    })
                  }}
                  <RouterLink to="/admin/sla" class="text-accent hover:underline">
                    {{ $t('admin-regional-effect-sla-link') }}
                  </RouterLink>
                </p>
              </div>
              <p v-else-if="row === 'language'" class="text-xs text-secondary">
                {{ $t('admin-regional-effect-language') }}
              </p>
              <p v-else-if="row === 'currency'" class="text-xs text-secondary">
                {{ $t('admin-regional-effect-currency') }}
              </p>
            </template>
          </RegionalRows>

          <div class="flex justify-end">
            <Button :loading="saving" data-test="regional-save" @click="save">
              {{ $t('admin-regional-save') }}
            </Button>
          </div>
        </div>
      </SectionCard>

      <SectionCard v-if="settings?.exchange_rates" content-padding="p-4 sm:p-5" data-setting-anchor="regional-exchange-rates">
        <template #title>{{ $t('admin-exchange-rates-heading') }}</template>
        <ExchangeRatesCard
          :state="settings.exchange_rates"
          :workspace-currency="settings.currency?.code ?? null"
          @update:state="setRates"
        />
      </SectionCard>
    </div>
  </div>
</template>
