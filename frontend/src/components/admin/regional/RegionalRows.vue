<script setup lang="ts">
/**
 * The four regional rows: time zone, country, language, currency. Each row is
 * its label, its value and Change, which opens the picker in place. A blank
 * value reads "Not set". A currency left to follow the country shows the
 * country's. Used by Regional settings, where each row carries its effect
 * line, and by the first admin's finished screen.
 */
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import type { RegionalSettings } from '@nosdesk/core/services/regionalService'
import { currencyName } from '@nosdesk/core/utils/money'
import Button from '@/components/common/Button.vue'
import BaseDropdown from '@/components/common/BaseDropdown.vue'
import SearchableDropdown, { type DropdownOption } from '@/components/common/SearchableDropdown.vue'
import { useTimezoneOptions } from '@/composables/useTimezoneOptions'
import { regionOfLanguage } from '@nosdesk/core/utils/regionalPrefill'
import { countryName, currencyOfCountry, type RegionalDraft } from './regionalDraft'

type Row = keyof RegionalDraft

const props = defineProps<{
  modelValue: RegionalDraft
  options: RegionalSettings['options']
  disabled?: boolean
}>()

const emit = defineEmits<{ (e: 'update:modelValue', value: RegionalDraft): void }>()

defineSlots<{
  /** The effect line under a row. */
  effect?(props: { row: Row }): unknown
}>()

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)

const editing = ref<Row | null>(null)

function set(row: Row, value: string): void {
  emit('update:modelValue', { ...props.modelValue, [row]: value === '' ? null : value })
  editing.value = null
}

const languageLabel = (code: string) => {
  const label = t(`settings-locale-${code}`)
  return label === `settings-locale-${code}` ? code : label
}

const zoneOptions = useTimezoneOptions()
const languageOptions = computed<DropdownOption[]>(() =>
  props.options.languages.map((code) => ({ value: code, label: languageLabel(code) })),
)
// A blank country follows the language's region once saved (the server's
// resolver, `services::regional`), so the rows show what the draft will
// read as, not what the saved settings read as.
const languageCountry = computed(() => {
  const region = regionOfLanguage(props.modelValue.language)
  return region && props.options.countries.some((c) => c.code === region) ? region : null
})
const country = computed(() => props.modelValue.country ?? languageCountry.value)
const countryOptions = computed<DropdownOption[]>(() => [
  {
    value: '',
    label: t('admin-regional-country-follow'),
    description: languageCountry.value ? countryName(languageCountry.value) : t('admin-regional-not-set'),
  },
  ...props.options.countries
    .map((c) => ({ value: c.code, label: countryName(c.code), description: c.code }))
    .sort((a, b) => a.label.localeCompare(b.label)),
])
const countryCurrency = computed(() => currencyOfCountry(props.options, country.value))
const currencyOptions = computed<DropdownOption[]>(() => [
  {
    value: '',
    label: t('admin-regional-currency-follow'),
    description: countryCurrency.value ?? t('admin-regional-not-set'),
  },
  ...props.options.currencies.map((code) => ({
    value: code,
    label: currencyName(code),
    description: code,
  })),
])

/** What each row shows: its value named, or null for "Not set". */
const shown = computed<Record<Row, string | null>>(() => {
  const v = props.modelValue
  const currency = v.currency ?? countryCurrency.value
  return {
    timeZone: v.timeZone,
    country: country.value ? countryName(country.value) : null,
    language: v.language ? languageLabel(v.language) : null,
    currency: currency ? `${currencyName(currency)} (${currency})` : null,
  }
})

/** Where settings search lands on each row (`settingsIndex.ts`). */
const ROW_ANCHORS: Record<Row, string> = {
  timeZone: 'regional-time-zone',
  country: 'regional-country',
  language: 'regional-language',
  currency: 'regional-currency',
}

const rows: { row: Row; labelKey: string }[] = [
  { row: 'timeZone', labelKey: 'admin-regional-time-zone' },
  { row: 'country', labelKey: 'admin-regional-country' },
  { row: 'language', labelKey: 'admin-regional-language' },
  { row: 'currency', labelKey: 'admin-regional-currency' },
]
</script>

<template>
  <!-- A container query, not a viewport one: the setup form's card is
       narrower than the page. Below 24rem the value sits under its label and
       wraps, so it reads in full; Change stays beside the pair. -->
  <div class="@container flex flex-col divide-y divide-default">
    <div
      v-for="{ row, labelKey } in rows"
      :key="row"
      class="flex flex-col gap-2 py-3 first:pt-0 last:pb-0"
      :data-test="`regional-row-${row}`"
      :data-setting-anchor="ROW_ANCHORS[row]"
    >
      <div class="flex items-center gap-3">
        <div class="flex min-w-0 flex-1 flex-col gap-0.5 @sm:flex-row @sm:items-center @sm:gap-3">
          <span class="text-sm text-secondary @sm:w-28 @sm:shrink-0">{{ $t(labelKey) }}</span>
          <span
            class="min-w-0 break-words text-sm @sm:flex-1 @sm:truncate"
            :class="shown[row] ? 'font-medium text-primary' : 'text-tertiary'"
            data-test="regional-value"
          >
            {{ shown[row] ?? $t('admin-regional-not-set') }}
          </span>
        </div>
        <Button
          size="sm"
          variant="ghost"
          class="shrink-0"
          :disabled="disabled"
          :aria-expanded="editing === row"
          data-test="regional-change"
          @click="editing = editing === row ? null : row"
        >
          {{ editing === row ? $t('admin-regional-done') : $t('admin-regional-change') }}
        </Button>
      </div>

      <template v-if="editing === row">
        <SearchableDropdown
          v-if="row === 'timeZone'"
          :model-value="modelValue.timeZone ?? ''"
          :options="zoneOptions"
          :label="$t(labelKey)"
          @update:model-value="set('timeZone', $event)"
        />
        <SearchableDropdown
          v-else-if="row === 'country'"
          :model-value="modelValue.country ?? ''"
          :options="countryOptions"
          :label="$t(labelKey)"
          @update:model-value="set('country', $event)"
        />
        <BaseDropdown
          v-else-if="row === 'language'"
          :model-value="modelValue.language ?? ''"
          :options="languageOptions"
          :label="$t(labelKey)"
          @update:model-value="set('language', $event as string)"
        />
        <SearchableDropdown
          v-else
          :model-value="modelValue.currency ?? ''"
          :options="currencyOptions"
          :label="$t(labelKey)"
          @update:model-value="set('currency', $event)"
        />
      </template>

      <slot name="effect" :row="row" />
    </div>
  </div>
</template>
