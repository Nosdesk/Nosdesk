import { describe, expect, it } from 'vitest'
import { SCORE, normalize, scoreMatch, splitWords, stem, wordMatches, type MatchFields } from './settingsMatch'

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

describe('stem', () => {
  it('meets a word with its plural and verb endings', () => {
    expect(stem('assignments')).toBe(stem('assignment'))
    expect(stem('assigned')).toBe(stem('assign'))
    expect(stem('assignee')).toBe(stem('assign'))
    expect(stem('alerts')).toBe('alert')
    expect(stem('routing')).toBe(stem('route'))
    expect(stem('addresses')).toBe('address')
    expect(stem('policies')).toBe('policy')
    expect(stem('status')).toBe(stem('statuses'))
  })

  it('keeps different words apart', () => {
    expect(stem('settings')).not.toBe(stem('setup'))
    expect(stem('payment')).not.toBe(stem('pay'))
    expect(stem('comment')).toBe('comment')
  })
})

describe('wordMatches', () => {
  it('takes a prefix while typing, or the same word with another ending', () => {
    expect(wordMatches('assig', 'assignment')).toBe(true)
    expect(wordMatches('assignments', 'assign')).toBe(true)
    expect(wordMatches('notifications', 'notification')).toBe(true)
  })

  it('forgives no misspelling', () => {
    expect(wordMatches('timezome', 'timezone')).toBe(false)
    expect(wordMatches('pasword', 'password')).toBe(false)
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

  it('forgives no slip: a misspelt word finds nothing', () => {
    expect(scoreMatch('timezome', timeZone)).toBe(0)
    expect(scoreMatch('tx', timeZone)).toBe(0)
  })

  it('finds a plural of a title word', () => {
    const rules = fields({ titles: ['Assignment rules'] })
    expect(scoreMatch('assignments', rules)).toBe(SCORE.titleWords)
  })

  it('matches descriptions last, by whole words only', () => {
    const f = fields({ titles: ['Branding'], descriptions: ['Your logo and colours'] })
    expect(scoreMatch('colours', f)).toBe(SCORE.description)
    // Not inside a word: "go" is in "logo" but isn't a word of it.
    expect(scoreMatch('go', f)).toBe(0)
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
