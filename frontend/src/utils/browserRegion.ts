import type { BrowserRegion } from '@nosdesk/core/utils/regionalPrefill'

/** This browser's region: the time zone it reports and its preferred
 * languages, for `regionalPrefill`. */
export function browserRegion(): BrowserRegion {
  let timeZone: string | null = null
  try {
    timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone || null
  } catch {
    timeZone = null
  }
  const languages = navigator.languages?.length
    ? navigator.languages
    : navigator.language
      ? [navigator.language]
      : []
  return { timeZone, languages }
}
