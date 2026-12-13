import apiClient from '../apiClient'

/** Where the workspace's country came from: an admin chose it, the region
 *  of the confirmed language, or the only country with location packs. */
export type CountrySource = 'set' | 'language' | 'location_pack'

/** Where the currency an amount without one takes came from. */
export type CurrencySource = 'set' | 'country'

export interface RegionalSettings {
  language: string
  time_zone: string
  country: { code: string; source: CountrySource } | null
  currency: { code: string; source: CurrencySource } | null
  /** Null until an admin saves: the values are the ones Nosdesk started with. */
  confirmed_at: string | null
  confirmed_by: string | null
  effects: {
    /** Open tickets with a due date and no time. */
    open_bare_due_dates: number
    /** The calendar SLA hours use; null while SLA is off. */
    sla_calendar: { name: string; time_zone: string } | null
  }
  options: {
    languages: string[]
    countries: { code: string; currency: string | null }[]
    currencies: string[]
  }
}

/** A change: a field left out keeps its value; `null` clears the country or
 *  the currency. Any save confirms the settings. */
export interface RegionalUpdate {
  language?: string
  time_zone?: string
  country?: string | null
  currency?: string | null
}

export const regionalService = {
  async get(): Promise<RegionalSettings> {
    const { data } = await apiClient.get<RegionalSettings>('/admin/regional')
    return data
  },

  async save(update: RegionalUpdate): Promise<RegionalSettings> {
    const { data } = await apiClient.patch<RegionalSettings>('/admin/regional', update)
    return data
  },
}
