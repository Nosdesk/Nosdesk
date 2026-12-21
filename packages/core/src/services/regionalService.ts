import apiClient from '../apiClient'
import type { ExchangeRatesState } from './exchangeRatesService'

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
  /** Which rates totals convert with, and the rates entered here. */
  exchange_rates: ExchangeRatesState
}

/** A change: a field left out keeps its value; `null` clears the country or
 *  the currency. Any save confirms the settings. */
export interface RegionalUpdate {
  language?: string
  time_zone?: string
  country?: string | null
  currency?: string | null
}

/** A workspace's stored regional columns, as `site_settings` holds them. */
export interface WorkspaceRegion {
  /** `default_locale`. */
  language: string
  /** Whether an admin has saved the regional settings. */
  confirmed: boolean
  country_code: string | null
  currency_code: string | null
}

/** What the resolver knows beyond the workspace's settings. Empty is the
 *  workspace alone; the job's place and the person's place join it later. */
export interface RegionalContext {
  /** The country of the only loaded location pack, if exactly one country
   *  has packs. */
  sole_pack_country?: string | null
}

/** Every assigned country code with its currency (`null` for one without),
 *  as `RegionalSettings.options.countries` lists them. */
export type CountryCurrencies = ReadonlyMap<string, string | null>

/** The assigned country a BCP 47 tag names as its region (`en-AU` AU). */
function languageRegion(tag: string, countries: CountryCurrencies): string | null {
  try {
    const region = new Intl.Locale(tag.trim()).region?.toUpperCase()
    return region && countries.has(region) ? region : null
  } catch {
    return null
  }
}

/**
 * The country and currency `workspace` resolves to in `context`, in the
 * server's order (`backend/src/services/regional.rs`, `resolve_in`):
 *
 * - Country: `country_code`; else the region of the language once an admin
 *   has confirmed the settings; else the only pack country; else none.
 * - Currency: `currency_code`; else the country's currency; else none.
 *
 * Both sides read one case table (`backend/tests/fixtures/regional_resolve.json`).
 */
export function resolveIn(
  workspace: WorkspaceRegion,
  context: RegionalContext,
  countries: CountryCurrencies,
): Pick<RegionalSettings, 'country' | 'currency'> {
  const set = workspace.country_code?.trim()
  const pack = context.sole_pack_country?.toUpperCase()
  const region = workspace.confirmed ? languageRegion(workspace.language, countries) : null
  const country: RegionalSettings['country'] =
    set && countries.has(set)
      ? { code: set, source: 'set' }
      : region
        ? { code: region, source: 'language' }
        : pack && countries.has(pack)
          ? { code: pack, source: 'location_pack' }
          : null
  const chosen = workspace.currency_code?.trim()
  const ofCountry = country ? countries.get(country.code) : null
  const currency: RegionalSettings['currency'] = chosen
    ? { code: chosen, source: 'set' }
    : ofCountry
      ? { code: ofCountry, source: 'country' }
      : null
  return { country, currency }
}

/**
 * The currency a person reads totals in: their preference, else the
 * workspace currency, else none. Display only: it never decides the
 * currency an amount is entered or stored in. Mirrors `display_currency`
 * in `backend/src/services/regional.rs`, through the same case table.
 */
export function displayCurrency(
  preference: string | null | undefined,
  workspace: string | null | undefined,
): string | null {
  return [preference, workspace].map((c) => c?.trim()).find((c) => !!c) ?? null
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
