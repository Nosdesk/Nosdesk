<script setup lang="ts">
/**
 * The currency the signed-in person reads totals in. Unset follows the
 * workspace currency. Display only: amounts always show in their own
 * currency, and a new amount starts in the workspace's whatever is chosen
 * here. While the workspace converts with exchange rates, totals in
 * other currencies also show an approximate total in this one.
 */
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { useAuthStore } from '@/stores/auth'
import { extractErrorMessage } from '@/utils/errors'
import userService from '@/services/userService'
import SectionCard from '@/components/common/SectionCard.vue'
import Icon from '@/components/common/Icon.vue'
import Button from '@/components/common/Button.vue'
import SearchableDropdown, { type DropdownOption } from '@/components/common/SearchableDropdown.vue'
import { currencyName } from '@nosdesk/core/utils/money'
import { CURRENCY_CODES } from '@nosdesk/core/constants/currencies'

const authStore = useAuthStore()
const fluent = useFluent()

const emit = defineEmits<{
  (e: 'success', message: string): void
  (e: 'error', message: string): void
}>()

/** The saved preference; '' follows the workspace. */
const saved = computed(() => authStore.user?.currency_code ?? '')
const selected = ref(saved.value)
watch(saved, (value) => {
  selected.value = value
})

const options = computed<DropdownOption[]>(() => [
  {
    value: '',
    label: fluent.$t('settings-display-currency-follow'),
    description: authStore.user?.workspace_currency ?? fluent.$t('settings-display-currency-workspace-none'),
  },
  ...CURRENCY_CODES.map((code) => ({ value: code, label: currencyName(code), description: code })),
])

const isUpdating = ref(false)
const dirty = computed(() => selected.value !== saved.value)

async function save() {
  const uuid = authStore.user?.uuid
  if (!uuid) return
  isUpdating.value = true
  try {
    const updated = await userService.updateUser(uuid, { currency_code: selected.value })
    // No message of its own, so the person reads the save failed line.
    if (!updated) throw new Error()
    // /auth/me resolves the currency totals show in.
    await authStore.fetchUserData({ force: true })
    emit('success', fluent.$t('settings-display-currency-saved'))
  } catch (e) {
    selected.value = saved.value
    emit('error', extractErrorMessage(e, fluent.$t('settings-display-currency-save-failed')))
  } finally {
    isUpdating.value = false
  }
}
</script>

<template>
  <SectionCard content-padding="p-4 sm:p-6">
    <template #leading>
      <Icon name="globe" class="text-accent-ui flex-shrink-0" />
    </template>
    <template #title>{{ $t('settings-display-currency-title') }}</template>

    <div class="flex flex-col gap-4">
      <div class="flex flex-col gap-2 sm:max-w-sm">
        <label class="text-sm font-medium text-primary">
          {{ $t('settings-display-currency-label') }}
        </label>
        <SearchableDropdown
          v-model="selected"
          :options="options"
          :disabled="isUpdating"
          :aria-label="$t('settings-display-currency-label')"
          :placeholder="$t('settings-display-currency-follow')"
          :search-placeholder="$t('settings-display-currency-search-placeholder')"
          :empty-message="$t('settings-display-currency-no-matches')"
          size="sm"
        />
        <p class="text-xs text-tertiary">{{ $t('settings-display-currency-effect') }}</p>
      </div>

      <div class="flex justify-end">
        <Button type="button" :disabled="!dirty" :loading="isUpdating" @click="save">
          {{ $t('settings-save') }}
        </Button>
      </div>
    </div>
  </SectionCard>
</template>
