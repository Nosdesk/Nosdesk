/**
 * The regional values as the rows edit them, and how they map to and from
 * the server's settings. A null currency follows the country: saved as null,
 * the server's resolver gives an amount without one the country's currency.
 */
import type { RegionalSettings, RegionalUpdate } from '@nosdesk/core/services/regionalService'
import type { RegionalPrefill } from '@nosdesk/core/utils/regionalPrefill'
import { getDateConfig } from '@nosdesk/core/utils/dateUtils'

export interface RegionalDraft {
  timeZone: string | null
  country: string | null
  language: string | null
  /** Null follows the country. */
  currency: string | null
}

/** The draft a saved workspace starts from. A country or currency an admin
 * chose stays chosen; one the workspace only reads as (a country from its
 * language, a currency from its country) stays derived, so saving doesn't
 * pin it. */
export function draftFromSettings(s: RegionalSettings): RegionalDraft {
  return {
    timeZone: s.time_zone,
    country: s.country?.source === 'set' ? s.country.code : null,
    language: s.language,
    currency: s.currency?.source === 'set' ? s.currency.code : null,
  }
}

/** The first admin's draft: the browser's values where it has them, the
 * workspace's own otherwise. */
export function draftFromPrefill(prefill: RegionalPrefill, s: RegionalSettings): RegionalDraft {
  const base = draftFromSettings(s)
  return {
    timeZone: prefill.timeZone ?? base.timeZone,
    country: prefill.country ?? base.country,
    language: prefill.language ?? base.language,
    currency: base.currency,
  }
}

/** The save for a draft: every row, so saving confirms all four. A blank time
 * zone or language is left out (the workspace keeps its own); a blank country
 * or a following currency is sent as null. */
export function updateFromDraft(d: RegionalDraft): RegionalUpdate {
  return {
    ...(d.timeZone ? { time_zone: d.timeZone } : {}),
    ...(d.language ? { language: d.language } : {}),
    country: d.country,
    currency: d.currency,
  }
}

/** The currency `country` uses, from the server's country list. */
export function currencyOfCountry(
  options: RegionalSettings['options'],
  country: string | null,
): string | null {
  if (!country) return null
  return options.countries.find((c) => c.code === country)?.currency ?? null
}

/** A country's name in the reader's language, or its code. */
export function countryName(code: string, locale?: string): string {
  try {
    return new Intl.DisplayNames(locale ?? getDateConfig().defaultLocale, { type: 'region' }).of(code) ?? code
  } catch {
    return code
  }
}
