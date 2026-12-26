import { afterEach, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import { CURRENCY_CODES } from '@nosdesk/core/constants/currencies'

const users = vi.hoisted(() => ({ updateUser: vi.fn() }))
vi.mock('@/services/userService', () => ({ default: users }))
const auth = vi.hoisted(() => ({
  state: null as null | {
    user: { uuid: string; currency_code?: string | null; workspace_currency?: string | null }
    fetchUserData: ReturnType<typeof vi.fn>
  },
}))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => auth.state }))

import DisplayCurrencySettings from '@/components/settings/DisplayCurrencySettings.vue'
import SearchableDropdown from '@/components/common/SearchableDropdown.vue'
import Button from '@/components/common/Button.vue'

let wrapper: VueWrapper | null = null

function mountAs(user: { currency_code?: string | null; workspace_currency?: string | null }) {
  auth.state = reactive({ user: { uuid: 'me', ...user }, fetchUserData: vi.fn().mockResolvedValue(null) })
  wrapper = mountWithProviders(DisplayCurrencySettings)
  return wrapper.findComponent(DisplayCurrencySettings)
}

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.clearAllMocks()
})

describe('DisplayCurrencySettings', () => {
  it('follows the workspace until chosen, and names the workspace currency', () => {
    const card = mountAs({ currency_code: null, workspace_currency: 'AUD' })
    const dropdown = card.findComponent(SearchableDropdown)
    expect(dropdown.props('modelValue')).toBe('')
    const options = dropdown.props('options') as { value: string; description?: string }[]
    expect(options[0]).toMatchObject({ value: '', description: 'AUD' })
    expect(card.findComponent(Button).props('disabled')).toBe(true)
  })

  it('offers the current ISO 4217 codes and no withdrawn ones', () => {
    const card = mountAs({ currency_code: null, workspace_currency: 'AUD' })
    const codes = (card.findComponent(SearchableDropdown).props('options') as { value: string }[]).map((o) => o.value)
    expect(codes.slice(1)).toEqual([...CURRENCY_CODES])
    for (const withdrawn of ['DEM', 'FRF', 'HRK', 'VEF']) expect(codes).not.toContain(withdrawn)
  })

  it('says so when the workspace has no currency, and offers no USD in its place', () => {
    const card = mountAs({ currency_code: null, workspace_currency: null })
    const options = card.findComponent(SearchableDropdown).props('options') as { description?: string }[]
    expect(options[0].description).toBe('settings-display-currency-workspace-none')
  })

  it('saves the chosen code and reads the resolved currency back', async () => {
    users.updateUser.mockResolvedValue({ uuid: 'me', currency_code: 'USD' })
    const card = mountAs({ currency_code: null, workspace_currency: 'AUD' })
    card.findComponent(SearchableDropdown).vm.$emit('update:modelValue', 'USD')
    await flushPromises()
    await card.findComponent(Button).trigger('click')
    await flushPromises()
    expect(users.updateUser).toHaveBeenCalledWith('me', { currency_code: 'USD' })
    expect(auth.state?.fetchUserData).toHaveBeenCalledWith({ force: true })
    expect(card.emitted('success')).toEqual([['settings-display-currency-saved']])
  })

  it('sends an empty code to follow the workspace again', async () => {
    users.updateUser.mockResolvedValue({ uuid: 'me', currency_code: null })
    const card = mountAs({ currency_code: 'USD', workspace_currency: 'AUD' })
    card.findComponent(SearchableDropdown).vm.$emit('update:modelValue', '')
    await flushPromises()
    await card.findComponent(Button).trigger('click')
    await flushPromises()
    expect(users.updateUser).toHaveBeenCalledWith('me', { currency_code: '' })
  })

  it('shows the server message when a save is refused, and keeps the saved choice', async () => {
    users.updateUser.mockRejectedValue({
      message: 'Request failed with status code 400',
      response: { status: 400, data: { message: "'HRK' is no longer a current currency" } },
    })
    const card = mountAs({ currency_code: null, workspace_currency: 'AUD' })
    const dropdown = card.findComponent(SearchableDropdown)
    dropdown.vm.$emit('update:modelValue', 'USD')
    await flushPromises()
    await card.findComponent(Button).trigger('click')
    await flushPromises()
    expect(card.emitted('error')).toEqual([["'HRK' is no longer a current currency"]])
    expect(dropdown.props('modelValue')).toBe('')
  })

  it('reads the save failed line when the save comes back empty', async () => {
    users.updateUser.mockResolvedValue(null)
    const card = mountAs({ currency_code: null, workspace_currency: 'AUD' })
    card.findComponent(SearchableDropdown).vm.$emit('update:modelValue', 'USD')
    await flushPromises()
    await card.findComponent(Button).trigger('click')
    await flushPromises()
    expect(card.emitted('error')).toEqual([['settings-display-currency-save-failed']])
  })
})
