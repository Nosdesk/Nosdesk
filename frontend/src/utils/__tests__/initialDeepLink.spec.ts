import { beforeEach, describe, expect, it } from 'vitest'
import { takeInitialDeepLink } from '@/utils/initialDeepLink'

describe('the launch deep link', () => {
  beforeEach(() => sessionStorage.clear())

  it('is followed once, and not again after a reload', () => {
    const url = 'https://help.example.com/tickets/42'
    expect(takeInitialDeepLink(url)).toBe(url)
    // A reload keeps sessionStorage; the plugin hands back the same URL.
    expect(takeInitialDeepLink(url)).toBeNull()
  })

  it('is followed when a later launch brings a different one', () => {
    expect(takeInitialDeepLink('https://help.example.com/tickets/1')).not.toBeNull()
    expect(takeInitialDeepLink('https://help.example.com/tickets/2')).toBe('https://help.example.com/tickets/2')
  })

  it('is none when the app was not opened by a link', () => {
    expect(takeInitialDeepLink(null)).toBeNull()
  })
})
