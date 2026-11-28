/**
 * The deep link the app was cold-started with, taken once per launch.
 *
 * The native plugin goes on returning the launch URL for the life of the
 * process, so a page reload (the tickets list's Try again) would follow it
 * again and leave the page the person was on. The URL is noted in
 * sessionStorage, which a reload keeps and a new launch starts empty.
 */
const TAKEN_KEY = 'nosdesk.initialDeepLinkTaken'

function session(): Storage | null {
  try {
    return typeof sessionStorage === 'undefined' ? null : sessionStorage
  } catch {
    return null
  }
}

/** `url` the first time this launch sees it, else null. */
export function takeInitialDeepLink(url: string | null, storage: Storage | null = session()): string | null {
  if (!url) return null
  try {
    if (storage?.getItem(TAKEN_KEY) === url) return null
    storage?.setItem(TAKEN_KEY, url)
  } catch {
    // Storage refused: follow the link, as before.
  }
  return url
}
