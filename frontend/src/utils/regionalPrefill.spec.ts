import { describe, expect, it } from 'vitest'
import {
  countryOfZone,
  regionOfLanguage,
  regionalPrefill,
  shippedLanguage,
} from '@nosdesk/core/utils/regionalPrefill'
import { ZONE_COUNTRIES } from '@nosdesk/core/utils/zoneCountries'

const SHIPPED = ['en-AU', 'en-GB', 'en-US', 'fr-FR', 'nl-NL']

describe('the zone table', () => {
  it('maps a zone that belongs to one country', () => {
    expect(countryOfZone('Australia/Sydney')).toBe('AU')
    expect(countryOfZone('America/Los_Angeles')).toBe('US')
  })

  it('maps the old names browsers still report', () => {
    expect(countryOfZone('Asia/Calcutta')).toBe('IN')
    expect(countryOfZone('Asia/Saigon')).toBe('VN')
  })

  it('leaves out a zone shared by several countries', () => {
    // Europe/Zurich covers CH, DE and LI; Europe/Paris covers FR and MC.
    expect(countryOfZone('Europe/Zurich')).toBeNull()
    expect(countryOfZone('Europe/Paris')).toBeNull()
    expect(countryOfZone('UTC')).toBeNull()
    expect(countryOfZone(null)).toBeNull()
  })

  it('holds only two-letter country codes', () => {
    for (const country of Object.values(ZONE_COUNTRIES)) expect(country).toMatch(/^[A-Z]{2}$/)
  })
})

describe('the language', () => {
  it('takes the first one Nosdesk ships, exactly or by language', () => {
    expect(shippedLanguage(['en-AU', 'en'], SHIPPED)).toBe('en-AU')
    expect(shippedLanguage(['de-DE', 'nl-BE'], SHIPPED)).toBe('nl-NL')
    expect(shippedLanguage(['fr-CA'], SHIPPED)).toBe('fr-FR')
  })

  it('falls back to en-US for any other English', () => {
    expect(shippedLanguage(['en-NZ'], SHIPPED)).toBe('en-US')
    expect(shippedLanguage(['en'], SHIPPED)).toBe('en-US')
  })

  it('is blank when nothing matches', () => {
    expect(shippedLanguage(['de-DE', 'ja'], SHIPPED)).toBeNull()
    expect(shippedLanguage([], SHIPPED)).toBeNull()
  })

  it('reads its region', () => {
    expect(regionOfLanguage('en-AU')).toBe('AU')
    expect(regionOfLanguage('nl')).toBeNull()
    expect(regionOfLanguage('not a tag')).toBeNull()
  })
})

describe('the prefill', () => {
  it('reads the country from a single-country zone before the language', () => {
    expect(regionalPrefill({ timeZone: 'Australia/Sydney', languages: ['en-GB'] }, SHIPPED)).toEqual({
      timeZone: 'Australia/Sydney',
      country: 'AU',
      language: 'en-GB',
    })
  })

  it('reads the region of the language when the zone is shared', () => {
    expect(regionalPrefill({ timeZone: 'Europe/Paris', languages: ['fr-FR'] }, SHIPPED)).toEqual({
      timeZone: 'Europe/Paris',
      country: 'FR',
      language: 'fr-FR',
    })
  })

  it('leaves the country blank when neither settles it', () => {
    expect(regionalPrefill({ timeZone: 'Europe/Zurich', languages: ['de'] }, SHIPPED)).toEqual({
      timeZone: 'Europe/Zurich',
      country: null,
      language: null,
    })
  })

  it('leaves out a country the server does not accept', () => {
    const p = regionalPrefill({ timeZone: 'UTC', languages: ['en-XA'] }, SHIPPED, ['AU', 'US'])
    expect(p.country).toBeNull()
    expect(p.language).toBe('en-US')
  })

  it('is blank for a browser that reports nothing', () => {
    expect(regionalPrefill({}, SHIPPED)).toEqual({ timeZone: null, country: null, language: null })
  })
})
