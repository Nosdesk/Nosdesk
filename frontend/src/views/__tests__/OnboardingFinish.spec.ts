import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { mountWithProviders } from '@/test/mountWithProviders'

// First-run setup signs the new administrator in and stays on its own finish
// screen, which offers the workspace or an import, instead of landing in the app.

const push = vi.hoisted(() => vi.fn())
vi.mock('vue-router', () => ({
  useRouter: () => ({ push, replace: vi.fn(), currentRoute: { value: { name: 'onboarding', query: {} } } }),
}))
const landAfterLogin = vi.hoisted(() => vi.fn(async () => {}))
vi.mock('@/router', () => ({
  default: { currentRoute: { value: { name: 'onboarding', query: {} } }, push, replace: vi.fn() },
  landAfterLogin,
}))
const post = vi.hoisted(() => vi.fn())
const get = vi.hoisted(() => vi.fn())
const patch = vi.hoisted(() => vi.fn())
vi.mock('@nosdesk/core/apiClient', () => ({
  default: {
    post,
    get,
    patch,
    defaults: { headers: { common: {} } },
    interceptors: { request: { use: vi.fn() }, response: { use: vi.fn() } },
  },
}))
const authService = vi.hoisted(() => ({
  checkSetupStatus: vi.fn(),
  setupInitialAdmin: vi.fn(),
  clearSetupStatusCache: vi.fn(),
}))
vi.mock('@nosdesk/core/services/authService', () => ({ default: authService }))
// The browser this admin set up from: Sydney, Australian English.
vi.mock('@/utils/browserRegion', () => ({
  browserRegion: () => ({ timeZone: 'Australia/Sydney', languages: ['en-AU', 'en'] }),
}))
// The animated hero needs a 2D canvas, which jsdom lacks.
vi.mock('@/components/auth/AuthLayout.vue', () => ({ default: { template: '<div><slot /></div>' } }))

import OnboardingView from '@/views/OnboardingView.vue'
import { useAuthStore } from '@/stores/auth'

const admin = { uuid: 'u-1', name: 'Ada Admin', email: 'ada@example.com', role: 'admin' }

let wrapper: VueWrapper | null = null

beforeEach(() => {
  sessionStorage.setItem('nosdesk-bootstrap-token', 'setup-token')
  authService.checkSetupStatus.mockResolvedValue({ requires_setup: true })
  authService.setupInitialAdmin.mockResolvedValue({ success: true })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  sessionStorage.clear()
  vi.clearAllMocks()
})

async function createAdministrator() {
  wrapper = mountWithProviders(OnboardingView)
  await flushPromises()
  await wrapper.find('input[autocomplete="name"]').setValue(admin.name)
  await wrapper.find('input[autocomplete="email"]').setValue(admin.email)
  await wrapper.find('#admin-password').setValue('correct horse')
  await wrapper.find('#confirm-password').setValue('correct horse')
  await wrapper.find('form').trigger('submit')
  await flushPromises()
  return wrapper
}

describe('OnboardingView', () => {
  it('stays on its finish screen, signed in, after creating the administrator', async () => {
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })

    const view = await createAdministrator()

    expect(post).toHaveBeenCalledWith('/auth/login', { email: admin.email, password: 'correct horse' })
    expect(useAuthStore().user?.email).toBe(admin.email)
    expect(landAfterLogin).not.toHaveBeenCalled()
    expect(push).not.toHaveBeenCalled()
    expect(view.find('[data-test="onboarding-open"]').exists()).toBe(true)
    expect(view.find('[data-test="onboarding-import"]').exists()).toBe(true)
  })

  it('says welcome once, with the setup header and its banner gone', async () => {
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })

    const view = await createAdministrator()

    const text = view.text()
    expect(text).toContain('onboarding-complete-title')
    expect(text).not.toContain('onboarding-welcome-title')
    expect(text).not.toContain('onboarding-welcome-subtitle')
    expect(text).not.toContain('onboarding-success-logging-in')
    expect(text).not.toContain('onboarding-progress-title')
    expect(text).toContain(admin.name)
    expect(text).toContain(admin.email)
    expect(view.find('h1').text()).toBe('onboarding-complete-title')
  })

  it('shows the workspace opening while the navigation runs', async () => {
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })
    const view = await createAdministrator()
    // The sync bootstrap keeps this navigation pending for a few seconds.
    push.mockReturnValueOnce(new Promise(() => {}))

    await view.find('[data-test="onboarding-open"]').trigger('click')

    const open = view.find('[data-test="onboarding-open"]')
    expect(open.text()).toContain('onboarding-complete-opening')
    expect(open.attributes('disabled')).toBeDefined()
    expect(open.find('[role="status"]').exists()).toBe(true)
    expect(view.find('[data-test="onboarding-import"]').attributes('disabled')).toBeDefined()
  })

  it('goes into the app or the import from the finish screen', async () => {
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })
    const view = await createAdministrator()

    await view.find('[data-test="onboarding-import"]').trigger('click')
    expect(push).toHaveBeenLastCalledWith({ name: 'admin-workspace-import' })

    await view.find('[data-test="onboarding-open"]').trigger('click')
    expect(push).toHaveBeenLastCalledWith('/')
  })
})

describe('signing in elsewhere', () => {
  it('still lands in the app', async () => {
    setActivePinia(createPinia())
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })

    expect(await useAuthStore().login({ email: admin.email, password: 'secret' })).toBe(true)
    expect(landAfterLogin).toHaveBeenCalledTimes(1)
  })
})

/** What the server offers the first admin for the workspace's region. */
const regionalOptions = {
  languages: ['en-AU', 'en-GB', 'en-US', 'fr-FR', 'nl-NL'],
  countries: [
    { code: 'AU', currency: 'AUD' },
    { code: 'US', currency: 'USD' },
  ],
  currencies: ['AUD', 'USD'],
}

describe('the region on the setup form', () => {
  beforeEach(() => {
    authService.checkSetupStatus.mockResolvedValue({ requires_setup: true, regional_options: regionalOptions })
  })

  const row = (view: VueWrapper, name: string) =>
    view.find(`[data-test="regional-row-${name}"] [data-test="regional-value"]`).text()

  async function openForm() {
    wrapper = mountWithProviders(OnboardingView)
    await flushPromises()
    return wrapper
  }

  it('shows the four rows read from the browser, each with Change', async () => {
    const view = await openForm()

    expect(view.find('form [data-test="onboarding-regional"]').exists()).toBe(true)
    expect(row(view, 'timeZone')).toBe('Australia/Sydney')
    expect(row(view, 'country')).toBe('Australia')
    // No catalogue is loaded here, so the language shows as its tag.
    expect(row(view, 'language')).toBe('en-AU')
    expect(row(view, 'currency')).toContain('(AUD)')
    expect(view.findAll('[data-test="regional-change"]')).toHaveLength(4)
  })

  it('sends them with the administrator, and the finished screen asks again for nothing', async () => {
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })
    const view = await createAdministrator()

    expect(authService.setupInitialAdmin).toHaveBeenCalledWith(
      expect.objectContaining({
        email: admin.email,
        regional: { time_zone: 'Australia/Sydney', language: 'en-AU', country: 'AU', currency: null },
      }),
      'setup-token',
    )
    expect(view.find('[data-test="onboarding-regional"]').exists()).toBe(false)
    await view.find('[data-test="onboarding-open"]').trigger('click')
    await flushPromises()
    expect(patch).not.toHaveBeenCalled()
    expect(get).not.toHaveBeenCalledWith('/admin/regional', expect.anything())
  })

  it('sends them before sign-in, so a required second factor loses nothing', async () => {
    // REQUIRE_ADMIN_MFA: sign-in answers that a second factor comes first,
    // and the next stop is its setup page, not the finished screen.
    post.mockResolvedValue({
      data: { success: false, mfa_setup_required: true, user_uuid: admin.uuid },
    })
    await createAdministrator()

    const sent = authService.setupInitialAdmin.mock.calls[0][0]
    expect(sent.regional).toEqual({
      time_zone: 'Australia/Sydney',
      language: 'en-AU',
      country: 'AU',
      currency: null,
    })
    expect(authService.setupInitialAdmin.mock.invocationCallOrder[0]).toBeLessThan(
      post.mock.invocationCallOrder[0],
    )
    expect(patch).not.toHaveBeenCalled()
  })

  it('goes straight to the second factor without claiming the admin is signed in', async () => {
    post.mockResolvedValue({
      data: { success: false, mfa_setup_required: true, user_uuid: admin.uuid },
    })
    const view = await createAdministrator()
    await new Promise((r) => setTimeout(r, 0))

    expect(view.text()).not.toContain('onboarding-complete-subtitle')
    expect(view.find('[data-test="onboarding-open"]').exists()).toBe(false)
    expect(view.text()).toContain('onboarding-progress-second-factor-title')
    expect(push).toHaveBeenCalledWith({ name: 'mfa-setup' })
  })

  it('sends what the admin changed', async () => {
    const view = await openForm()
    const rows = view.findComponent({ name: 'RegionalRows' })
    rows.vm.$emit('update:modelValue', {
      timeZone: 'Pacific/Auckland',
      country: null,
      language: 'en-US',
      currency: 'USD',
    })
    await flushPromises()
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })
    await view.find('input[autocomplete="name"]').setValue(admin.name)
    await view.find('input[autocomplete="email"]').setValue(admin.email)
    await view.find('#admin-password').setValue('correct horse')
    await view.find('#confirm-password').setValue('correct horse')
    await view.find('form').trigger('submit')
    await flushPromises()

    expect(authService.setupInitialAdmin.mock.calls[0][0].regional).toEqual({
      time_zone: 'Pacific/Auckland',
      language: 'en-US',
      country: null,
      currency: 'USD',
    })
  })

  it('stays away, and sends nothing, on a server that offers no options', async () => {
    authService.checkSetupStatus.mockResolvedValue({ requires_setup: true })
    post.mockResolvedValue({ data: { success: true, csrf_token: 'csrf', user: admin } })
    const view = await createAdministrator()

    expect(view.find('[data-test="onboarding-regional"]').exists()).toBe(false)
    expect(authService.setupInitialAdmin.mock.calls[0][0]).not.toHaveProperty('regional')
  })
})
