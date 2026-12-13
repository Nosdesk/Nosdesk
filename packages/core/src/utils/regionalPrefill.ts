/**
 * The regional values a new workspace starts from, read from the browser:
 * the time zone it reports, the country that zone belongs to (only when it
 * belongs to one country), else the region of the browser's language, and
 * the first language Nosdesk ships. A value the browser doesn't settle is
 * left blank for the person to choose; nothing is guessed past the zone
 * table. The currency follows the country and is looked up by the caller,
 * which holds the country list. Headless: the browser's values come in
 * (`frontend/src/utils/browserRegion.ts` reads them).
 */
import { ZONE_COUNTRIES } from './zoneCountries'

export interface RegionalPrefill {
  timeZone: string | null
  country: string | null
  language: string | null
}

export interface BrowserRegion {
  /** `Intl.DateTimeFormat().resolvedOptions().timeZone`. */
  timeZone?: string | null
  /** `navigator.languages`, most preferred first. */
  languages?: readonly string[]
}

/** The country `zone` belongs to, when it belongs to exactly one. */
export function countryOfZone(zone: string | null | undefined): string | null {
  return (zone && ZONE_COUNTRIES[zone]) || null
}

/** The region subtag of a BCP 47 tag (`en-AU` AU), upper case, or null. */
export function regionOfLanguage(tag: string | null | undefined): string | null {
  if (!tag) return null
  try {
    const region = new Intl.Locale(tag).region
    return region && /^[A-Z]{2}$/.test(region) ? region : null
  } catch {
    return null
  }
}

/**
 * The first of `languages` Nosdesk ships: an exact match first (`en-AU`),
 * else the shipped locale for the same language (`fr-CA` fr-FR; any other
 * English en-US). Null when none matches.
 */
export function shippedLanguage(languages: readonly string[], shipped: readonly string[]): string | null {
  const lower = shipped.map((s) => s.toLowerCase())
  for (const tag of languages) {
    const exact = lower.indexOf(tag.toLowerCase())
    if (exact >= 0) return shipped[exact]
    const language = tag.split(/[-_]/)[0].toLowerCase()
    const same =
      language === 'en' ? lower.indexOf('en-us') : lower.findIndex((s) => s.split('-')[0] === language)
    if (same >= 0) return shipped[same]
  }
  return null
}

/**
 * The prefill for `browser`, given the locales Nosdesk ships and, when
 * known, the country codes it accepts (a region outside them is left blank).
 */
export function regionalPrefill(
  browser: BrowserRegion,
  shipped: readonly string[],
  countries?: readonly string[],
): RegionalPrefill {
  const languages = browser.languages ?? []
  const known = (code: string | null) => (code && (!countries || countries.includes(code)) ? code : null)
  const country = known(countryOfZone(browser.timeZone)) ?? known(regionOfLanguage(languages[0]))
  return {
    timeZone: browser.timeZone || null,
    country,
    language: shippedLanguage(languages, shipped),
  }
}
