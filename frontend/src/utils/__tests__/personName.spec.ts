import { describe, it, expect } from 'vitest'
import { erasedPersonLabel, personName } from '@nosdesk/core/utils/personName'

describe('personName', () => {
  it('calls a person erased only when erased_at is set', () => {
    expect(personName({ name: '', erased_at: '2026-12-09T00:00:00Z' })).toBe(erasedPersonLabel())
    expect(personName({ name: 'Casey', erased_at: null })).toBe('Casey')
  })

  // A person not loaded yet, or not found, is not erased.
  it("uses the caller's fallback for a person it can't name", () => {
    expect(personName(null, 'Unknown')).toBe('Unknown')
    expect(personName(undefined)).toBe('')
    expect(personName({ name: '' }, 'Unknown')).toBe('Unknown')
  })
})
