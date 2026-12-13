/**
 * The approximate total beside per-currency totals, in the reader's display
 * currency (their preference, else the workspace's), labelled with the date
 * of the rates it rests on. Display only: nothing converted is sent back.
 */
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useFluent } from 'fluent-vue'
import { exchangeRatesService } from '@nosdesk/core/services/exchangeRatesService'
import { approxTotal, formatApprox, type CurrencyAmount } from '@nosdesk/core/utils/exchangeRates'
import { formatDate } from '@nosdesk/core/utils/dateUtils'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useAuthStore } from '@/stores/auth'

export const exchangeRatesKey = ['exchange-rates'] as const

/** The rates the workspace converts with. Staff only, so `enabled` is false
 *  for anyone else. */
export function useExchangeRates(enabled: MaybeRefOrGetter<boolean> = true) {
  return useWorkspaceQuery({
    key: [...exchangeRatesKey],
    query: () => exchangeRatesService.get(),
    enabled: () => toValue(enabled),
    staleTime: 10 * 60 * 1000,
  })
}

/** Today in UTC, as YYYY-MM-DD, which rate dates are counted from. */
function today(): string {
  return new Date().toISOString().slice(0, 10)
}

/** `about(totals)`: "about A$1,345 at rates of 13 Dec", or null when
 *  there is nothing to convert or a currency has no rate. */
export function useApproxTotal(enabled: MaybeRefOrGetter<boolean> = true) {
  const rates = useExchangeRates(enabled)
  const auth = useAuthStore()
  const fluent = useFluent()
  const target = computed(() => auth.user?.effective_currency ?? null)

  function about(totals: readonly CurrencyAmount[]): string | null {
    const r = rates.data.value
    if (!r || r.source === 'off') return null
    const total = approxTotal(totals, r.rates, target.value, r.stale_after_days, today())
    if (!total) return null
    const amount = formatApprox(total.value, total.currency)
    if (!total.date) return fluent.$t('exchange-rates-about', { amount })
    const date = formatDate(`${total.date}T12:00:00Z`, 'date', 'UTC')
    return fluent.$t(total.stale ? 'exchange-rates-about-stale' : 'exchange-rates-about-dated', {
      amount,
      date,
    })
  }

  return { about }
}
