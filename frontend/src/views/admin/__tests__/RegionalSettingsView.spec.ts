import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { RegionalSettings } from '@nosdesk/core/services/regionalService'
import {
  draftFromPrefill,
  draftFromSettings,
  updateFromDraft,
} from '@/components/admin/regional/regionalDraft'

// Regional settings: four rows, each with its value and what it affects; a
// workspace nobody saved says so until the page is saved, changed or not.

vi.mock('vue-router', () => ({
  RouterLink: defineComponent({
    props: { to: { type: String, required: true } },
    setup: (props, { slots }) => () => h('a', { href: props.to }, slots.default?.()),
  }),
}))
vi.mock('@nosdesk/core/stores/toast', () => ({
  useToastStore: () => ({ success: vi.fn(), error: vi.fn() }),
}))
const auth = vi.hoisted(() => ({ fetchUserData: vi.fn(async () => {}) }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => auth }))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))

const OPTIONS: RegionalSettings['options'] = {
  languages: ['en-US', 'en-AU', 'fr-FR'],
  countries: [
    { code: 'AU', currency: 'AUD' },
    { code: 'NZ', currency: 'NZD' },
    { code: 'US', currency: 'USD' },
  ],
  currencies: ['AUD', 'NZD', 'USD'],
}

function settings(overrides: Partial<RegionalSettings> = {}): RegionalSettings {
  return {
    language: 'en-US',
    time_zone: 'UTC',
    country: null,
    currency: null,
    confirmed_at: null,
    confirmed_by: null,
    effects: { open_bare_due_dates: 14, sla_calendar: null },
    options: OPTIONS,
    ...overrides,
  }
}

const service = vi.hoisted(() => ({ get: vi.fn(), save: vi.fn() }))
vi.mock('@nosdesk/core/services/regionalService', () => ({ regionalService: service }))

import RegionalSettingsView from '../RegionalSettingsView.vue'

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.clearAllMocks()
})

async function open(s: RegionalSettings) {
  service.get.mockResolvedValue(s)
  wrapper = mountWithProviders(RegionalSettingsView, {}, {}, [[PiniaColada, {}] as never])
  await flushPromises()
  return wrapper
}

const value = (page: VueWrapper, row: string) =>
  page.find(`[data-test="regional-row-${row}"] [data-test="regional-value"]`).text()

describe('a workspace nobody has saved', () => {
  it('says the values are the ones Nosdesk started with, and shows them', async () => {
    const page = await open(settings())
    expect(page.find('[data-test="regional-never-set"]').exists()).toBe(true)
    expect(value(page, 'timeZone')).toBe('UTC')
    expect(value(page, 'country')).toBe('admin-regional-not-set')
    expect(value(page, 'currency')).toBe('admin-regional-not-set')
  })

  it('loses the line once saved with nothing changed, sending all four', async () => {
    const page = await open(settings())
    service.save.mockResolvedValue(settings({ confirmed_at: '2026-12-14T00:00:00Z' }))
    await page.find('[data-test="regional-save"]').trigger('click')
    await flushPromises()

    expect(service.save).toHaveBeenCalledWith({
      time_zone: 'UTC',
      language: 'en-US',
      country: null,
      currency: null,
    })
    expect(page.find('[data-test="regional-never-set"]').exists()).toBe(false)
  })
})

describe('a country the workspace only reads as', () => {
  it('is shown but not pinned by a save', async () => {
    const derived = settings({
      language: 'en-AU',
      confirmed_at: '2026-12-14T00:00:00Z',
      country: { code: 'AU', source: 'language' },
      currency: { code: 'AUD', source: 'country' },
    })
    const page = await open(derived)
    expect(value(page, 'country')).not.toBe('admin-regional-not-set')
    expect(value(page, 'currency')).toContain('AUD')
    service.save.mockResolvedValue(derived)
    await page.find('[data-test="regional-save"]').trigger('click')
    await flushPromises()
    expect(service.save).toHaveBeenCalledWith(expect.objectContaining({ country: null, currency: null }))
  })
})

describe('after a save', () => {
  it('reads the session again when the zone or language changed, and not otherwise', async () => {
    const page = await open(settings())
    service.save.mockResolvedValue(settings({ confirmed_at: '2026-12-14T00:00:00Z' }))
    await page.find('[data-test="regional-save"]').trigger('click')
    await flushPromises()
    expect(auth.fetchUserData).not.toHaveBeenCalled()

    service.save.mockResolvedValue(settings({ time_zone: 'Australia/Sydney', confirmed_at: '2026-12-14T00:00:00Z' }))
    await page.find('[data-test="regional-save"]').trigger('click')
    await flushPromises()
    expect(auth.fetchUserData).toHaveBeenCalledWith({ force: true })
  })
})

describe('the effect lines', () => {
  it('count the open tickets a time zone change affects', async () => {
    const page = await open(settings({ confirmed_at: '2026-12-14T00:00:00Z' }))
    expect(page.find('[data-test="regional-never-set"]').exists()).toBe(false)
    expect(page.find('[data-test="regional-effect-time-zone"]').text()).toBe('admin-regional-effect-time-zone')
    expect(page.find('[data-test="regional-row-currency"]').text()).toContain('admin-regional-effect-currency')
    expect(page.find('[data-test="regional-row-language"]').text()).toContain('admin-regional-effect-language')
  })

  it('name the SLA calendar only while SLA is on', async () => {
    let page = await open(settings())
    expect(page.find('[data-test="regional-effect-sla"]').exists()).toBe(false)
    wrapper?.unmount()

    page = await open(
      settings({ effects: { open_bare_due_dates: 0, sla_calendar: { name: 'Office hours', time_zone: 'UTC' } } }),
    )
    const sla = page.find('[data-test="regional-effect-sla"]')
    expect(sla.exists()).toBe(true)
    expect(sla.find('a').attributes('href')).toBe('/admin/sla')
  })
})

describe('the currency row', () => {
  it("shows the country's currency while it follows the country", async () => {
    const page = await open(
      settings({
        country: { code: 'NZ', source: 'set' },
        currency: { code: 'NZD', source: 'country' },
        confirmed_at: '2026-12-14T00:00:00Z',
      }),
    )
    expect(value(page, 'currency')).toContain('(NZD)')
    service.save.mockResolvedValue(settings())
    await page.find('[data-test="regional-save"]').trigger('click')
    await flushPromises()
    // Still following: saved as null, not pinned to NZD.
    expect(service.save).toHaveBeenCalledWith(expect.objectContaining({ country: 'NZ', currency: null }))
  })
})

describe('the draft', () => {
  it('keeps a chosen currency and lets a derived one follow the country', () => {
    expect(
      draftFromSettings(settings({ currency: { code: 'EUR', source: 'set' }, country: { code: 'AU', source: 'set' } })),
    ).toEqual({ timeZone: 'UTC', country: 'AU', language: 'en-US', currency: 'EUR' })
    expect(draftFromSettings(settings({ currency: { code: 'AUD', source: 'country' } })).currency).toBeNull()
  })

  it('takes the browser values over the workspace defaults for the first admin', () => {
    const draft = draftFromPrefill({ timeZone: 'Australia/Sydney', country: 'AU', language: null }, settings())
    expect(draft).toEqual({ timeZone: 'Australia/Sydney', country: 'AU', language: 'en-US', currency: null })
    expect(updateFromDraft(draft)).toEqual({
      time_zone: 'Australia/Sydney',
      language: 'en-US',
      country: 'AU',
      currency: null,
    })
  })

  it('leaves a blank time zone or language out of the save', () => {
    expect(updateFromDraft({ timeZone: null, country: null, language: null, currency: null })).toEqual({
      country: null,
      currency: null,
    })
  })
})
