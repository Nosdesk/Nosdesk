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
  it('maps a zone to the country it is named for', () => {
    expect(countryOfZone('Australia/Sydney')).toBe('AU')
    expect(countryOfZone('America/Los_Angeles')).toBe('US')
    expect(countryOfZone('America/Phoenix')).toBe('US')
  })

  it('maps zones other countries share or link to, to their own country', () => {
    // Europe/Paris also covers MC, Europe/Zurich also DE and LI, and
    // Europe/Amsterdam is now a link to Europe/Brussels.
    expect(countryOfZone('Europe/London')).toBe('GB')
    expect(countryOfZone('Pacific/Auckland')).toBe('NZ')
    expect(countryOfZone('Europe/Paris')).toBe('FR')
    expect(countryOfZone('Europe/Amsterdam')).toBe('NL')
    expect(countryOfZone('Europe/Berlin')).toBe('DE')
    expect(countryOfZone('Europe/Rome')).toBe('IT')
    expect(countryOfZone('Europe/Zurich')).toBe('CH')
    expect(countryOfZone('America/Toronto')).toBe('CA')
    expect(countryOfZone('Asia/Singapore')).toBe('SG')
    expect(countryOfZone('Asia/Tokyo')).toBe('JP')
  })

  it('maps the old names browsers still report', () => {
    expect(countryOfZone('Asia/Calcutta')).toBe('IN')
    expect(countryOfZone('Asia/Saigon')).toBe('VN')
  })

  it('maps no country for a zone that names none', () => {
    expect(countryOfZone('UTC')).toBeNull()
    expect(countryOfZone('Etc/GMT+10')).toBeNull()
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
  it('reads the country from the zone before the language', () => {
    expect(regionalPrefill({ timeZone: 'Australia/Sydney', languages: ['en-GB'] }, SHIPPED)).toEqual({
      timeZone: 'Australia/Sydney',
      country: 'AU',
      language: 'en-GB',
    })
    // An admin in New Zealand with an American English browser.
    expect(regionalPrefill({ timeZone: 'Pacific/Auckland', languages: ['en-US'] }, SHIPPED)).toEqual({
      timeZone: 'Pacific/Auckland',
      country: 'NZ',
      language: 'en-US',
    })
  })

  it('reads the region of the language when the zone names no country', () => {
    expect(regionalPrefill({ timeZone: 'UTC', languages: ['fr-FR'] }, SHIPPED)).toEqual({
      timeZone: 'UTC',
      country: 'FR',
      language: 'fr-FR',
    })
  })

  it('leaves the country blank when neither settles it', () => {
    expect(regionalPrefill({ timeZone: 'Etc/GMT-3', languages: ['de'] }, SHIPPED)).toEqual({
      timeZone: 'Etc/GMT-3',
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
