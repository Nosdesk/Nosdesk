import apiClient from '../apiClient'

/** Which rates a workspace converts totals with: the European Central
 *  Bank's daily reference rates (entered rates winning), only the rates its
 *  admins entered, or none. */
export type ExchangeRatesSource = 'off' | 'ecb' | 'manual'

/** 1 `base` = `rate` `quote`, as of `date` (YYYY-MM-DD). */
export interface ExchangeRate {
  base: string
  quote: string
  rate: number
  date: string
  source: 'ecb' | 'manual'
}

/** The rates a workspace converts with, for display only. */
export interface ExchangeRates {
  source: ExchangeRatesSource
  rates: ExchangeRate[]
  /** A fetched rate older than this many days reads as not updated. */
  stale_after_days: number
}

/** A rate an admin entered: 1 `base` = `rate` `quote`. */
export interface ManualExchangeRate {
  base: string
  quote: string
  rate: number
  updated_at: string
  updated_by: string | null
}

/** The exchange rates row of the regional settings. */
export interface ExchangeRatesState {
  source: ExchangeRatesSource
  /** Whether an admin chose `source`, or it follows the deployment. */
  chosen: boolean
  /** What a workspace that never chose converts with on this server. */
  default_source: ExchangeRatesSource
  /** The day of the latest reference rates, and when they were fetched. */
  fetched_on: string | null
  fetched_at: string | null
  manual: ManualExchangeRate[]
  stale_after_days: number
  /** Whether only a platform admin can choose `ecb` here: on a self-hosted
   *  server, where it makes the whole server fetch the rates. */
  ecb_needs_platform_admin: boolean
}

export const exchangeRatesService = {
  /** Staff only. */
  async get(): Promise<ExchangeRates> {
    const { data } = await apiClient.get<ExchangeRates>('/exchange-rates')
    return data
  },

  /** `null` follows the deployment. */
  async setSource(source: ExchangeRatesSource | null): Promise<ExchangeRatesState> {
    const { data } = await apiClient.put<ExchangeRatesState>('/admin/exchange-rates', { source })
    return data
  },

  async setManual(base: string, quote: string, rate: string): Promise<ExchangeRatesState> {
    const { data } = await apiClient.put<ExchangeRatesState>(
      `/admin/exchange-rates/manual/${encodeURIComponent(base)}/${encodeURIComponent(quote)}`,
      { rate },
    )
    return data
  },

  async deleteManual(base: string, quote: string): Promise<ExchangeRatesState> {
    const { data } = await apiClient.delete<ExchangeRatesState>(
      `/admin/exchange-rates/manual/${encodeURIComponent(base)}/${encodeURIComponent(quote)}`,
    )
    return data
  },
}
