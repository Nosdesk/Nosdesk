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
 * - Endings don't matter: "assignments" finds "Assignment" and "auto-assign"
 *   (`stem`). Nothing else is forgiven: no edit distance, no fuzzy matching,
 *   so a result is always explained by a word the person typed.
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

/**
 * A word's stem, for English plurals and verb endings: "assignments",
 * "assigned", "assignee" and "assign" share `assign`; "alerts" is `alert`; "routing" and
 * "route" share `rout`. Deliberately small: it only strips endings, so two
 * words meet only when one is the other with an ending, never by spelling
 * being close. Words of three letters or fewer are left as they are.
 */
export function stem(word: string): string {
  let w = word
  if (w.length <= 3) return w
  if (w.endsWith('ies') && w.length > 4) w = `${w.slice(0, -3)}y`
  else if (/(ss|sh|ch|x|z)es$/.test(w)) w = w.slice(0, -2)
  else if (w.endsWith('s') && !/(ss|us|is)$/.test(w)) w = w.slice(0, -1)
  if (w.endsWith('ment') && w.length >= 9) w = w.slice(0, -4)
  else if (w.endsWith('ing') && w.length >= 7) w = w.slice(0, -3)
  else if (w.endsWith('ee') && w.length >= 7) w = w.slice(0, -2)
  else if (w.endsWith('ed') && w.length >= 6) w = w.slice(0, -2)
  if (w.length > 4 && w.endsWith('e')) w = w.slice(0, -1)
  return w
}

/** Whether a query word finds a word of the text: it starts it (the person
 *  is still typing), or both are the same word with another ending. */
export function wordMatches(queryWord: string, textWord: string): boolean {
  return textWord.startsWith(queryWord) || stem(queryWord) === stem(textWord)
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
} as const

/** Does every query word find a word of `text`? */
function allWordsStart(queryWords: string[], textWords: string[]): boolean {
  return queryWords.every((q) => textWords.some((w) => wordMatches(q, w)))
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

  if (f.descriptions.some((d) => allWordsStart(qWords, words(d)))) return SCORE.description
  return 0
}

/** Split a translated list of search words ("fuseau, heure, horaire"). */
export function splitWords(list: string | null | undefined): string[] {
  if (!list) return []
  return list
    .split(',')
    .map((w) => w.trim())
    .filter(Boolean)
}
