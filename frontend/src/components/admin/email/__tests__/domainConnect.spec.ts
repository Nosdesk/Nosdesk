import { describe, expect, it } from 'vitest'
import { outcome, readReturn, withoutReturn } from '../domainConnect'

const token = 'email-dkim.1800000000.0123abcd.ffee'

describe('readReturn', () => {
  it('reads the state carried in the redirect URI', () => {
    expect(readReturn({ dc_state: token })).toEqual({ state: token })
  })

  it('falls back to the spec state only when it is one of ours', () => {
    expect(readReturn({ state: token })).toEqual({ state: token })
    expect(readReturn({ state: 'someone-elses' })).toBeNull()
  })

  it('carries the provider error', () => {
    expect(readReturn({ dc_state: token, error: 'access_denied' })).toEqual({
      state: token,
      error: 'access_denied',
    })
  })

  it('ignores an ordinary page load', () => {
    expect(readReturn({})).toBeNull()
    expect(readReturn({ tab: 'activity' })).toBeNull()
    expect(readReturn({ dc_state: '  ' })).toBeNull()
  })
})

describe('withoutReturn', () => {
  it('drops only the return keys', () => {
    expect(
      withoutReturn({
        tab: 'setup',
        dc_state: token,
        state: token,
        error: 'x',
        error_description: 'y',
      }),
    ).toEqual({ tab: 'setup' })
  })
})

describe('outcome', () => {
  const base = {
    service: 'email-dkim' as const,
    error: null,
    verification_status: null,
    record_state: null,
  }

  it('reports a cancel softly and other errors as failures', () => {
    expect(outcome({ ...base, error: 'access_denied' }).key).toBe('email-domain-connect-cancelled')
    expect(outcome({ ...base, error: 'server_error' })).toEqual({
      tone: 'error',
      key: 'email-domain-connect-failed',
    })
  })

  it('reports the DKIM verify result', () => {
    expect(outcome({ ...base, verification_status: 'verified' })).toEqual({
      tone: 'success',
      key: 'email-domain-connect-verified',
    })
    expect(outcome({ ...base, verification_status: 'pending' }).key).toBe(
      'email-domain-connect-pending',
    )
  })

  it('reports DMARC added, or a second DMARC record as a conflict', () => {
    expect(outcome({ ...base, service: 'email-dmarc', record_state: 'match' }).key).toBe(
      'email-domain-connect-dmarc-added',
    )
    expect(outcome({ ...base, service: 'email-dmarc', record_state: 'conflict' })).toEqual({
      tone: 'error',
      key: 'email-domain-connect-dmarc-conflict',
    })
  })

  it('reports two DKIM records at the selector as a conflict', () => {
    expect(
      outcome({ ...base, verification_status: 'pending', record_state: 'conflict' }),
    ).toEqual({ tone: 'error', key: 'email-domain-dkim-conflict' })
  })
})
