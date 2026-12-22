<!--
Language and time: the person's own language and time zone, filled in from
what the browser says. Saved on Continue through the same call as Settings >
Language, so the flow and Settings are one setting.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import { useAuthStore } from '@/stores/auth'
import { useDateStore } from '@nosdesk/core/stores/dateStore'
import { SUPPORTED_LOCALES } from '@/i18n'
import userService from '@/services/userService'
import BaseDropdown from '@/components/common/BaseDropdown.vue'
import SearchableDropdown, { type DropdownOption } from '@/components/common/SearchableDropdown.vue'
import { useTimezoneOptions } from '@/composables/useTimezoneOptions'

const fluent = useFluent()
const authStore = useAuthStore()
const dateStore = useDateStore()

const initialLocale = dateStore.userLocale ?? ''
const initialTimezone = dateStore.userTimezone
const locale = ref<string>(initialLocale)
const timezone = ref<string>(initialTimezone)

const localeOptions = computed(() => [
  { value: '', label: fluent.$t('settings-locale-site-default') },
  ...SUPPORTED_LOCALES.map((code) => ({
    value: code,
    label: fluent.$t(`settings-locale-${code}`) || code,
  })),
])
const ianaOptions = useTimezoneOptions()
const timezoneOptions = computed<DropdownOption[]>(() => [
  {
    value: 'system',
    label: fluent.$t('settings-timezone-use-device'),
    description: dateStore.browserTimezone,
  },
  ...ianaOptions.value,
])

/** Saves only what changed. Throws so the flow can stay on the step. */
async function commit(): Promise<void> {
  const uuid = authStore.user?.uuid
  if (!uuid) return
  if (locale.value === initialLocale && timezone.value === initialTimezone) return
  const updated = await userService.updateUser(uuid, {
    locale: locale.value,
    timezone: timezone.value === 'system' ? '' : timezone.value,
  })
  if (updated) dateStore.loadFromUser(updated)
}

defineExpose({ commit })
</script>

<template>
  <div class="flex flex-col gap-4">
    <div class="flex flex-col gap-2">
      <label class="text-sm font-medium text-primary">{{ $t('settings-language-label') }}</label>
      <BaseDropdown v-model="locale" :options="localeOptions" :placeholder="$t('settings-language-label')" />
    </div>
    <div class="flex flex-col gap-2">
      <label class="text-sm font-medium text-primary">{{ $t('settings-timezone-label') }}</label>
      <SearchableDropdown
        v-model="timezone"
        :options="timezoneOptions"
        :aria-label="$t('settings-timezone-label')"
        :placeholder="$t('settings-timezone-label')"
        :search-placeholder="$t('settings-timezone-search-placeholder')"
        :empty-message="$t('settings-timezone-no-matches')"
      />
    </div>
  </div>
</template>
