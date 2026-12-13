<script setup lang="ts">
/**
 * Exchange rates: which rates totals convert with (none, the European
 * Central Bank's daily reference rates, or only rates entered here), when
 * the reference rates were last fetched, and the rates an admin entered.
 * A converted total is approximate and display only; stored amounts never
 * change. Each change saves at once.
 */
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import {
  exchangeRatesService,
  type ExchangeRatesSource,
  type ExchangeRatesState,
} from '@nosdesk/core/services/exchangeRatesService'
import { currencyName } from '@nosdesk/core/utils/money'
import { formatDate } from '@nosdesk/core/utils/dateUtils'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { extractErrorMessage } from '@/utils/errors'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { exchangeRatesKey } from '@/composables/useExchangeRates'
import Button from '@/components/common/Button.vue'
import BaseDropdown from '@/components/common/BaseDropdown.vue'
import SearchableDropdown, { type DropdownOption } from '@/components/common/SearchableDropdown.vue'
import FormInput from '@/components/common/FormInput.vue'

const props = defineProps<{
  state: ExchangeRatesState
  /** The workspace currency, which entered rates convert into. */
  workspaceCurrency: string | null
  currencies: string[]
}>()

const emit = defineEmits<{ (e: 'update:state', value: ExchangeRatesState): void }>()

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
const toast = useToastStore()
const queryCache = useWorkspaceQueryCache()

const saving = ref(false)

const sourceOptions = computed(() =>
  (['off', 'ecb', 'manual'] as ExchangeRatesSource[]).map((value) => ({
    value,
    label: t(`admin-exchange-rates-source-${value}`),
  })),
)

const day = (d: string) => formatDate(`${d}T12:00:00Z`, 'date', 'UTC')

/** The line under the source: what it does here, and when rates came. */
const sourceEffect = computed(() => {
  const s = props.state
  if (s.source === 'off') return t('admin-exchange-rates-effect-off')
  if (s.source === 'manual') return t('admin-exchange-rates-effect-manual')
  return s.fetched_on
    ? t('admin-exchange-rates-effect-ecb', { date: day(s.fetched_on) })
    : t('admin-exchange-rates-effect-ecb-pending')
})

async function apply(run: () => Promise<ExchangeRatesState>, done?: string): Promise<boolean> {
  saving.value = true
  try {
    const next = await run()
    emit('update:state', next)
    await queryCache.invalidateQueries({ key: [...exchangeRatesKey] })
    if (done) toast.success(done)
    return true
  } catch (err) {
    toast.error(extractErrorMessage(err, t('admin-exchange-rates-save-error')))
    return false
  } finally {
    saving.value = false
  }
}

function setSource(value: ExchangeRatesSource): void {
  if (value === props.state.source && props.state.chosen) return
  void apply(() => exchangeRatesService.setSource(value), t('admin-exchange-rates-saved'))
}

// --- Entered rates -------------------------------------------------------

const newBase = ref('')
const newRate = ref('')
const baseOptions = computed<DropdownOption[]>(() =>
  props.currencies
    .filter((code) => code !== props.workspaceCurrency)
    .map((code) => ({ value: code, label: currencyName(code), description: code })),
)
const canAdd = computed(() => !!props.workspaceCurrency && !!newBase.value && newRate.value.trim() !== '')

async function addRate(): Promise<void> {
  if (!props.workspaceCurrency || !canAdd.value) return
  const base = newBase.value
  const quote = props.workspaceCurrency
  const ok = await apply(
    () => exchangeRatesService.setManual(base, quote, newRate.value.trim()),
    t('admin-exchange-rates-rate-saved'),
  )
  if (ok) {
    newBase.value = ''
    newRate.value = ''
  }
}

function removeRate(base: string, quote: string): void {
  void apply(() => exchangeRatesService.deleteManual(base, quote), t('admin-exchange-rates-rate-removed'))
}
</script>

<template>
  <div class="flex flex-col gap-4" data-test="exchange-rates">
    <div class="flex flex-col gap-2">
      <BaseDropdown
        :model-value="state.source"
        :options="sourceOptions"
        :label="$t('admin-exchange-rates-source')"
        :disabled="saving"
        data-test="exchange-rates-source"
        @update:model-value="setSource($event as ExchangeRatesSource)"
      />
      <p class="text-xs text-secondary" data-test="exchange-rates-effect">{{ sourceEffect }}</p>
    </div>

    <div v-if="state.source !== 'off'" class="flex flex-col gap-3 border-t border-default pt-4">
      <div class="flex flex-col gap-1">
        <h3 class="text-sm font-medium text-primary">{{ $t('admin-exchange-rates-manual-heading') }}</h3>
        <p class="text-xs text-secondary">
          {{
            state.source === 'ecb'
              ? $t('admin-exchange-rates-manual-wins')
              : $t('admin-exchange-rates-manual-only')
          }}
        </p>
      </div>

      <ul v-if="state.manual.length" class="flex flex-col divide-y divide-default" data-test="exchange-rates-manual">
        <li
          v-for="rate in state.manual"
          :key="`${rate.base}-${rate.quote}`"
          class="flex items-center gap-3 py-2 text-sm"
        >
          <span class="min-w-0 flex-1 tabular-nums text-primary">
            {{ $t('admin-exchange-rates-pair', { base: rate.base, rate: String(rate.rate), quote: rate.quote }) }}
          </span>
          <span class="text-xs text-tertiary">{{ day(rate.updated_at.slice(0, 10)) }}</span>
          <Button size="sm" variant="ghost" :disabled="saving" @click="removeRate(rate.base, rate.quote)">
            {{ $t('admin-exchange-rates-remove') }}
          </Button>
        </li>
      </ul>

      <p v-if="!workspaceCurrency" class="text-xs text-secondary" data-test="exchange-rates-no-currency">
        {{ $t('admin-exchange-rates-needs-currency') }}
      </p>
      <form v-else class="flex flex-wrap items-end gap-3" @submit.prevent="addRate">
        <SearchableDropdown
          v-model="newBase"
          class="min-w-48 flex-1"
          :options="baseOptions"
          :label="$t('admin-exchange-rates-currency')"
          :disabled="saving"
        />
        <FormInput
          v-model="newRate"
          class="w-40"
          inputmode="decimal"
          :label="$t('admin-exchange-rates-rate', { quote: workspaceCurrency })"
          :placeholder="$t('admin-exchange-rates-rate-placeholder')"
          :disabled="saving"
        />
        <Button type="submit" :disabled="saving || !canAdd" data-test="exchange-rates-add">
          {{ $t('admin-exchange-rates-add') }}
        </Button>
      </form>
    </div>
  </div>
</template>
