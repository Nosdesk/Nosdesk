/**
 * How a settings search matches: plain functions, no Vue, so the rules are
 * tested on their own (`settingsMatch.spec.ts`).
 *
 * - Case and accents fold: "fuseau horaire" finds "Fuseau Horaire", "theme"
 *   finds "Thème".
 * - Every word of the query has to start a word somewhere in the setting's
 *   text (title, page, search words): "zone time" finds "Time zone".
 * - Spaces don't matter: "timezone" finds "Time zone" and "time zone" finds
 *   "timezone".
 * - One slip in a longer word is forgiven ("timezome"), ranked last.
 *
 * A setting's text is the reader's language and en-US together, so a person
 * who reads Nosdesk in French and types the English word still lands.
 */

/** Lower case, accents and punctuation gone, single spaces. */
export function normalize(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .toLocaleLowerCase('en-US')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim()
}

function words(text: string): string[] {
  const n = normalize(text)
  return n ? n.split(' ') : []
}

function compact(text: string): string {
  return normalize(text).replace(/ /g, '')
}

/** Whether `a` becomes `b` with at most one insertion, deletion, substitution
 *  or swap of neighbours. */
export function withinOneEdit(a: string, b: string): boolean {
  if (a === b) return true
  const la = a.length
  const lb = b.length
  if (Math.abs(la - lb) > 1) return false
  if (la === lb) {
    const diffs: number[] = []
    for (let i = 0; i < la; i++) if (a[i] !== b[i]) diffs.push(i)
    if (diffs.length === 1) return true
    return (
      diffs.length === 2 &&
      diffs[1] === diffs[0] + 1 &&
      a[diffs[0]] === b[diffs[1]] &&
      a[diffs[1]] === b[diffs[0]]
    )
  }
  const [s, l] = la < lb ? [a, b] : [b, a]
  let i = 0
  let j = 0
  let skipped = false
  while (i < s.length && j < l.length) {
    if (s[i] === l[j]) {
      i++
      j++
    } else if (skipped) {
      return false
    } else {
      skipped = true
      j++
    }
  }
  return true
}

/** The text one setting is found by, already in the languages to search. */
export interface MatchFields {
  /** Its title, in each language searched. */
  titles: string[]
  /** The page it sits on, in each language searched. */
  pages: string[]
  /** Search words: the registry's and the translated ones. */
  keywords: string[]
  /** A description, where there is one. */
  descriptions: string[]
}

/** Score tiers. A higher tier always outranks a lower one. */
export const SCORE = {
  titleExact: 100,
  titlePrefix: 90,
  titleWords: 80,
  keywordExact: 70,
  keywordWords: 60,
  pageWords: 40,
  anyWords: 30,
  description: 20,
  typo: 10,
} as const

/** Does every query word start a word of `text`? */
function allWordsStart(queryWords: string[], textWords: string[]): boolean {
  return queryWords.every((q) => textWords.some((w) => w.startsWith(q)))
}

/** How well `query` matches, or 0 for not at all. */
export function scoreMatch(query: string, f: MatchFields): number {
  const q = normalize(query)
  if (!q) return 0
  const qWords = q.split(' ')
  const qCompact = q.replace(/ /g, '')

  const titles = f.titles.map(normalize).filter(Boolean)
  if (titles.some((t) => t === q || t.replace(/ /g, '') === qCompact)) return SCORE.titleExact
  if (titles.some((t) => t.startsWith(q) || t.replace(/ /g, '').startsWith(qCompact))) return SCORE.titlePrefix
  if (titles.some((t) => allWordsStart(qWords, t.split(' ')))) return SCORE.titleWords

  const keywords = f.keywords.map(normalize).filter(Boolean)
  if (keywords.some((k) => k === q || k.replace(/ /g, '') === qCompact)) return SCORE.keywordExact
  if (keywords.some((k) => allWordsStart(qWords, k.split(' ')) || k.replace(/ /g, '').startsWith(qCompact))) {
    return SCORE.keywordWords
  }

  if (f.pages.some((p) => allWordsStart(qWords, words(p)))) return SCORE.pageWords

  // Words spread across the title, page and search words together:
  // "regional currency" is the Currency row on Regional settings.
  const everything = [...f.titles, ...f.pages, ...f.keywords].flatMap(words)
  if (allWordsStart(qWords, everything)) return SCORE.anyWords

  if (f.descriptions.some((d) => compact(d).includes(qCompact) || allWordsStart(qWords, words(d)))) {
    return SCORE.description
  }

  // One slip per query word of five letters or more; shorter words must match.
  const typoTargets = [...f.titles, ...f.keywords].flatMap(words)
  const forgiven = qWords.every((qw) =>
    typoTargets.some((w) =>
      w.startsWith(qw) || (qw.length >= 5 && (withinOneEdit(qw, w) || withinOneEdit(qw, w.slice(0, qw.length)))),
    ),
  )
  return forgiven ? SCORE.typo : 0
}

/** Split a translated list of search words ("fuseau, heure, horaire"). */
export function splitWords(list: string | null | undefined): string[] {
  if (!list) return []
  return list
    .split(',')
    .map((w) => w.trim())
    .filter(Boolean)
}
