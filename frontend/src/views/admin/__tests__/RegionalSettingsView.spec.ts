import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { RegionalSettings } from '@nosdesk/core/services/regionalService'
import type { ExchangeRatesState } from '@nosdesk/core/services/exchangeRatesService'
import {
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
const auth = vi.hoisted(() => ({ fetchUserData: vi.fn(async () => {}), isPlatformAdmin: false }))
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

const RATES_OFF: ExchangeRatesState = {
  source: 'off',
  chosen: false,
  default_source: 'off',
  fetched_on: null,
  fetched_at: null,
  manual: [],
  stale_after_days: 7,
  ecb_needs_platform_admin: false,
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
    exchange_rates: RATES_OFF,
    ...overrides,
  }
}

const service = vi.hoisted(() => ({ get: vi.fn(), save: vi.fn() }))
vi.mock('@nosdesk/core/services/regionalService', () => ({ regionalService: service }))
const rates = vi.hoisted(() => ({ setSource: vi.fn(), setManual: vi.fn(), deleteManual: vi.fn() }))
vi.mock('@nosdesk/core/services/exchangeRatesService', () => ({ exchangeRatesService: rates }))

import RegionalSettingsView from '../RegionalSettingsView.vue'

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  auth.isPlatformAdmin = false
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
    // The rows show what saving gives: a blank country follows the language.
    expect(value(page, 'country')).toBe('United States')
    expect(value(page, 'currency')).toContain('(USD)')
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

describe('the country row', () => {
  it('follows the language the draft has, before it is saved', async () => {
    const page = await open(settings({ confirmed_at: '2026-12-14T00:00:00Z' }))
    // en-US, no country set: it reads as the United States.
    expect(value(page, 'country')).toBe('United States')
    expect(value(page, 'currency')).toContain('(USD)')

    const rows = page.findComponent({ name: 'RegionalRows' })
    rows.vm.$emit('update:modelValue', { timeZone: 'UTC', country: null, language: 'en-AU', currency: null })
    await flushPromises()
    expect(value(page, 'country')).toBe('Australia')
    expect(value(page, 'currency')).toContain('(AUD)')
  })

  it('offers going back to the language once a country is chosen', async () => {
    const page = await open(
      settings({ confirmed_at: '2026-12-14T00:00:00Z', country: { code: 'NZ', source: 'set' } }),
    )
    expect(value(page, 'country')).toBe('New Zealand')
    await page.find('[data-test="regional-row-country"] [data-test="regional-change"]').trigger('click')
    const picker = page.findAllComponents({ name: 'SearchableDropdown' }).at(-1)!
    const options = picker.props('options') as { value: string; label: string }[]
    expect(options[0]).toMatchObject({ value: '', label: 'admin-regional-country-follow' })

    picker.vm.$emit('update:modelValue', '')
    await flushPromises()
    expect(value(page, 'country')).toBe('United States')
    service.save.mockResolvedValue(settings({ confirmed_at: '2026-12-14T00:00:00Z' }))
    await page.find('[data-test="regional-save"]').trigger('click')
    await flushPromises()
    expect(service.save).toHaveBeenCalledWith(expect.objectContaining({ country: null }))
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

  it('leaves a blank time zone or language out of the save', () => {
    expect(updateFromDraft({ timeZone: null, country: null, language: null, currency: null })).toEqual({
      country: null,
      currency: null,
    })
  })
})

describe('the exchange rates card', () => {
  it('fetches nothing while off, and saves a source at once', async () => {
    const page = await open(settings({ currency: { code: 'AUD', source: 'set' } }))
    const card = page.find('[data-test="exchange-rates"]')
    expect(card.find('[data-test="exchange-rates-effect"]').text()).toBe('admin-exchange-rates-effect-off')
    expect(card.find('[data-test="exchange-rates-manual"]').exists()).toBe(false)

    const today = new Date().toISOString().slice(0, 10)
    rates.setSource.mockResolvedValue({ ...RATES_OFF, source: 'ecb', chosen: true, fetched_on: today })
    page.findComponent({ name: 'ExchangeRatesCard' }).findComponent({ name: 'BaseDropdown' }).vm.$emit('update:modelValue', 'ecb')
    await flushPromises()
    expect(rates.setSource).toHaveBeenCalledWith('ecb')
    expect(page.find('[data-test="exchange-rates-effect"]').text()).toBe('admin-exchange-rates-effect-ecb')
    // The regional settings were not saved, so not confirmed by this.
    expect(service.save).not.toHaveBeenCalled()
  })

  it('follows this server again, and says when the fetched rates stopped updating', async () => {
    const chosen: ExchangeRatesState = { ...RATES_OFF, source: 'ecb', chosen: true, fetched_on: '2000-01-03' }
    const page = await open(settings({ currency: { code: 'AUD', source: 'set' }, exchange_rates: chosen }))
    expect(page.find('[data-test="exchange-rates-effect"]').text()).toBe('admin-exchange-rates-effect-ecb-stale')
    const dropdown = page.findComponent({ name: 'ExchangeRatesCard' }).findComponent({ name: 'BaseDropdown' })
    expect(dropdown.props('modelValue')).toBe('ecb')
    expect((dropdown.props('options') as { value: string }[]).map((o) => o.value)).toEqual([
      'default',
      'off',
      'ecb',
      'manual',
    ])

    rates.setSource.mockResolvedValue(RATES_OFF)
    dropdown.vm.$emit('update:modelValue', 'default')
    await flushPromises()
    expect(rates.setSource).toHaveBeenCalledWith(null)
    expect(dropdown.props('modelValue')).toBe('default')
  })

  it('lists entered rates into the workspace currency and adds one', async () => {
    const state: ExchangeRatesState = {
      ...RATES_OFF,
      source: 'manual',
      chosen: true,
      manual: [
        { base: 'USD', quote: 'AUD', rate: 1.52, updated_at: '2026-12-10T03:00:00Z', updated_by: null },
      ],
    }
    const page = await open(settings({ currency: { code: 'AUD', source: 'set' }, exchange_rates: state }))
    expect(page.findAll('[data-test="exchange-rates-manual"] li')).toHaveLength(1)

    rates.setManual.mockResolvedValue(state)
    const card = page.findComponent({ name: 'ExchangeRatesCard' })
    card.findComponent({ name: 'SearchableDropdown' }).vm.$emit('update:modelValue', 'NZD')
    await card.find('input').setValue('0.91')
    await card.find('form').trigger('submit')
    await flushPromises()
    expect(rates.setManual).toHaveBeenCalledWith('NZD', 'AUD', '0.91')
  })

  it('offers every current currency but the workspace one for an entered rate', async () => {
    const state: ExchangeRatesState = { ...RATES_OFF, source: 'manual', chosen: true }
    const page = await open(settings({ currency: { code: 'AUD', source: 'set' }, exchange_rates: state }))
    const picker = page.findComponent({ name: 'ExchangeRatesCard' }).findComponent({ name: 'SearchableDropdown' })
    const codes = (picker.props('options') as { value: string }[]).map((o) => o.value)
    expect(codes).toContain('NZD')
    expect(codes).toContain('JPY')
    expect(codes).not.toContain('AUD')
    // Withdrawn codes are never offered.
    expect(codes).not.toContain('HRK')
    expect(codes).not.toContain('DEM')
  })

  const ecbOption = (page: VueWrapper) =>
    (
      page.findComponent({ name: 'ExchangeRatesCard' }).findComponent({ name: 'BaseDropdown' }).props('options') as {
        value: string
        disabled?: boolean
        description?: string
      }[]
    ).find((o) => o.value === 'ecb')!

  it('on a self-hosted server, leaves the reference rates to its owner', async () => {
    const selfHosted: ExchangeRatesState = { ...RATES_OFF, ecb_needs_platform_admin: true }
    const page = await open(settings({ exchange_rates: selfHosted }))
    expect(ecbOption(page).disabled).toBe(true)
    expect(ecbOption(page).description).toBe('admin-exchange-rates-source-ecb-owner-only')
  })

  it('lets the server owner pick the reference rates on a self-hosted server', async () => {
    auth.isPlatformAdmin = true
    const page = await open(settings({ exchange_rates: { ...RATES_OFF, ecb_needs_platform_admin: true } }))
    expect(ecbOption(page).disabled).toBeFalsy()
  })

  it('lets a workspace admin pick the reference rates on Cloud', async () => {
    const page = await open(settings())
    expect(ecbOption(page).disabled).toBeFalsy()
    expect(ecbOption(page).description).toBeUndefined()
  })

  it('asks for a workspace currency before a rate can be entered', async () => {
    const page = await open(settings({ exchange_rates: { ...RATES_OFF, source: 'manual', chosen: true } }))
    expect(page.find('[data-test="exchange-rates-no-currency"]').exists()).toBe(true)
    expect(page.find('[data-test="exchange-rates-add"]').exists()).toBe(false)
  })
})
