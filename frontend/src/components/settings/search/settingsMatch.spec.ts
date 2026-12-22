import { describe, expect, it } from 'vitest'
import { SCORE, normalize, scoreMatch, splitWords, withinOneEdit, type MatchFields } from './settingsMatch'

const fields = (over: Partial<MatchFields> = {}): MatchFields => ({
  titles: [],
  pages: [],
  keywords: [],
  descriptions: [],
  ...over,
})

describe('normalize', () => {
  it('folds case, accents and punctuation', () => {
    expect(normalize('  Thème — Mode SOMBRE! ')).toBe('theme mode sombre')
    expect(normalize("Fuseau\u00a0horaire")).toBe('fuseau horaire')
    expect(normalize('Sign-in methods')).toBe('sign in methods')
  })
})

describe('withinOneEdit', () => {
  it('allows one insertion, deletion, substitution or swap', () => {
    expect(withinOneEdit('timezome', 'timezone')).toBe(true)
    expect(withinOneEdit('passwrd', 'password')).toBe(true)
    expect(withinOneEdit('passwords', 'password')).toBe(true)
    expect(withinOneEdit('pasword', 'password')).toBe(true)
    expect(withinOneEdit('tiemzone', 'timezone')).toBe(true)
    expect(withinOneEdit('tmiezoen', 'timezone')).toBe(false)
  })
})

describe('scoreMatch', () => {
  const timeZone = fields({ titles: ['Time zone'], pages: ['Language'], keywords: ['timezone', 'tz'] })

  it('ranks an exact title over a prefix over spread words', () => {
    expect(scoreMatch('time zone', timeZone)).toBe(SCORE.titleExact)
    expect(scoreMatch('timezone', timeZone)).toBe(SCORE.titleExact)
    expect(scoreMatch('time z', timeZone)).toBe(SCORE.titlePrefix)
    expect(scoreMatch('zone time', timeZone)).toBe(SCORE.titleWords)
  })

  it('finds by search words and by page plus title together', () => {
    expect(scoreMatch('tz', timeZone)).toBe(SCORE.keywordExact)
    expect(scoreMatch('language time', timeZone)).toBe(SCORE.anyWords)
  })

  it('needs every word of the query', () => {
    expect(scoreMatch('time zone printer', timeZone)).toBe(0)
  })

  it('forgives one slip in a longer word, and ranks it last', () => {
    expect(scoreMatch('timezome', timeZone)).toBe(SCORE.typo)
    expect(scoreMatch('tx', timeZone)).toBe(0)
  })

  it('matches descriptions last among real matches', () => {
    const f = fields({ titles: ['Branding'], descriptions: ['Your logo and colours'] })
    expect(scoreMatch('colours', f)).toBe(SCORE.description)
  })

  it('matches nothing for an empty query', () => {
    expect(scoreMatch('   ', timeZone)).toBe(0)
  })
})

describe('splitWords', () => {
  it('splits a translated list and drops blanks', () => {
    expect(splitWords(' fuseau horaire, heure locale ,, ')).toEqual(['fuseau horaire', 'heure locale'])
    expect(splitWords(null)).toEqual([])
  })
})
