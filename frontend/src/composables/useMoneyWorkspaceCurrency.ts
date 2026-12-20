/**
 * Keeps the workspace currency that `formatMoney` reads amounts against
 * current: an AUD workspace's own dollars show as `$`, USD beside them as
 * `US$`. Staff read it from the record types endpoint, which says the
 * currency, or the one the workspace locale suggests; for anyone else it
 * stays unknown and money formats as the locale has it.
 */
import { onScopeDispose, watchEffect } from 'vue'
import { setWorkspaceCurrency } from '@nosdesk/core/utils/money'
import { useAuthStore } from '@/stores/auth'
import { useAssetRecordTypes } from '@/composables/useAssetTimeline'

export function useMoneyWorkspaceCurrency(): void {
  const auth = useAuthStore()
  const { currency, suggestedCurrency } = useAssetRecordTypes(() => auth.isTechnician)
  watchEffect(() =>
    setWorkspaceCurrency(auth.isTechnician ? (currency.value ?? suggestedCurrency.value) : null),
  )
  onScopeDispose(() => setWorkspaceCurrency(null))
}
