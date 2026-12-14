/**
 * The rates a staff bootstrap carries in `__meta__.exchange_rates`: the same
 * the server converts with, so pooled rollups have them from the first
 * render. `GET /api/exchange-rates` answers fresher (a warm launch catches
 * up by delta and never reads `__meta__`), so the query's answer wins once
 * it has one; see `useExchangeRates`.
 */
import { readonly, ref } from 'vue'
import type { ExchangeRates } from '@nosdesk/core/services/exchangeRatesService'

const state = ref<ExchangeRates | null>(null)

/** The bootstrap's rates. Absent or null (an older backend, a requester, a
 *  failed read) keeps what is held. */
export function applyMetaExchangeRates(rates: ExchangeRates | null | undefined): void {
  if (rates) state.value = rates
}

/** Forget them, when the user logs out or switches workspace. */
export function resetMetaExchangeRates(): void {
  state.value = null
}

export const metaExchangeRates = readonly(state)
