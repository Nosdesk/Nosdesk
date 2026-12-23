import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { SetupState } from '@nosdesk/core/services/setupService'

// Setup: Email and Notifications with their settings line by line, then one
// value per row, each a fact from the server with a way in. A new workspace
// reads as one; a month in, the same rows say what was seen.

const route = vi.hoisted(() => ({ hash: '' }))
vi.mock('vue-router', () => ({
  useRoute: () => route,
  RouterLink: defineComponent({
    props: { to: { type: String, required: true } },
    setup: (props, { slots }) => () => h('a', { href: props.to }, slots.default?.()),
  }),
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))
const runtime = vi.hoisted(() => ({ tauri: false }))
vi.mock('@/platform', () => ({ isTauriRuntime: () => runtime.tauri }))

const service = vi.hoisted(() => ({ get: vi.fn() }))
vi.mock('@nosdesk/core/services/setupService', () => ({ setupService: service }))

import SetupView from '../SetupView.vue'

function setupState(overrides: Partial<SetupState> = {}): SetupState {
  return {
    untouched: true,
    email: {
      addresses: [
        {
          channel_id: null,
          kind: 'managed',
          name: null,
          address: 'support@brightspark.nosdesk.example',
          enabled: true,
          last_received_at: null,
        },
      ],
      sends_from: 'support@brightspark.nosdesk.example',
      sending_mode: 'fallback',
      domain_verified: false,
      last_received_at: null,
      last_sent_at: null,
      new_mail_goes_to: { kind: 'triage', trying_out: [] },
      can_forward: true,
      evidence: 'not_checked',
    },
    notifications: { new_request_delivery: ['in_app', 'push'], staff: 1, evidence: 'not_checked' },
    mobile_app: { devices: [] },
    team: {
      staff_count: 1,
      staff: [{ uuid: '00000000-0000-4000-8000-000000000001', name: 'Jess Marlow' }],
      pending_invites: 0,
      oldest_invite_at: null,
    },
    regional: { language: 'en-AU', time_zone: 'Australia/Sydney', country: 'AU', currency: 'AUD', confirmed_at: null },
    features: { tucked: [], sla_on: false },
    request_form: { enabled: false, email_verification: true },
    portal_sign_in: { providers: [] },
    imports: { completed: 0, last_completed_at: null },
    checked_at: new Date().toISOString(),
    ...overrides,
  }
}

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  runtime.tauri = false
  route.hash = ''
  vi.clearAllMocks()
})

async function open(s: SetupState) {
  service.get.mockResolvedValue(s)
  wrapper = mountWithProviders(SetupView, {}, {}, [[PiniaColada, {}] as never])
  await flushPromises()
  return wrapper
}

const row = (page: VueWrapper, id: string) => page.find(`[data-test="setup-row-${id}"]`)
const value = (page: VueWrapper, id: string) => row(page, id).find('[data-test="setup-row-value"]').text()

describe('a new workspace', () => {
  it('shows where customers write and that nothing has arrived, with the switcher line', async () => {
    const page = await open(setupState())
    expect(page.find('[data-test="setup-bring-it"]').exists()).toBe(true)
    const email = page.find('[data-test="setup-email"]')
    expect(email.text()).toContain('support@brightspark.nosdesk.example')
    expect(email.text()).toContain('setup-email-new-mail-triage')
    expect(page.find('[data-test="setup-email-status"]').text()).toBe('setup-email-nothing-yet')
    expect(email.find('a').attributes('href')).toBe('/admin/channels')
  })

  it('names the only staff member and states every other part as it is', async () => {
    const page = await open(setupState())
    expect(value(page, 'team')).toContain('setup-team-only')
    expect(value(page, 'mobile-app')).toBe('setup-app-none')
    expect(value(page, 'request-form')).toBe('setup-form-off')
    expect(value(page, 'portal-sign-in')).toBe('setup-sign-in-email-link')
    expect(value(page, 'imports')).toBe('setup-imports-none')
    expect(value(page, 'regional')).toContain('setup-regional-never-set')
    expect(row(page, 'team').find('a').attributes('href')).toBe('/users')
    expect(row(page, 'request-form').find('a').attributes('href')).toBe('/admin/guest-access')
    // Features has no page of its own yet.
    expect(row(page, 'features').find('a').exists()).toBe(false)
  })

  it('says the app is in use when it is open in the app', async () => {
    runtime.tauri = true
    const page = await open(setupState())
    expect(value(page, 'mobile-app')).toBe('setup-app-in-use')
  })
})

describe('where new requests go', () => {
  it('says Triage, who is told and how to start routing, outside the card link', async () => {
    const page = await open(setupState())
    const routing = page.find('[data-test="setup-routing"]')
    expect(routing.find('[data-test="setup-routing-told"]').text()).toBe('setup-email-new-mail-triage-solo')
    expect(routing.find('[data-test="setup-routing-link"]').attributes('href')).toBe('/admin/rules')
    expect(routing.find('[data-test="setup-routing-undo"]').text()).toBe('setup-email-routing-undo')
    expect(routing.findAll('[data-test="setup-routing-rule"]')).toHaveLength(0)
    // Not nested in the card's link to the channels.
    expect(page.find('[data-test="setup-email"] > a [data-test="setup-routing"]').exists()).toBe(false)
  })

  it('names each routing rule with a link, and a failing one links to its failures', async () => {
    const s = setupState()
    s.email.new_mail_goes_to = {
      kind: 'rules',
      rules: [
        { id: 7, name: 'Route printers to Facilities', failed_recently: { count: 3, reason: 'no_assignable_team_member' } },
        { id: 8, name: 'Route the rest', failed_recently: null },
      ],
      trying_out: [{ id: 9, name: 'Try it' }],
    }
    const page = await open(s)
    expect(page.find('[data-test="setup-email"]').text()).toContain('setup-email-new-mail-rules')
    const rules = page.findAll('[data-test="setup-routing-rule"]')
    expect(rules.map((r) => [r.text(), r.attributes('href')])).toEqual([
      ['Route printers to Facilities', '/admin/rules/7'],
      ['Route the rest', '/admin/rules/8'],
    ])
    const failures = page.findAll('[data-test="setup-routing-failure"]')
    expect(failures).toHaveLength(1)
    expect(failures[0].attributes('href')).toBe('/admin/rules/activity?rule=7&status=failed')
    expect(page.find('[data-test="setup-routing-trying"]').attributes('href')).toBe('/admin/rules/9')
    expect(page.find('[data-test="setup-routing-link"]').exists()).toBe(false)
    expect(page.find('[data-test="setup-routing-told"]').exists()).toBe(false)
    expect(page.find('[data-test="setup-routing-undo"]').exists()).toBe(true)
  })
})

describe('a workspace in use', () => {
  it('says when mail last arrived and a reply went out, and loses the switcher line', async () => {
    const now = new Date().toISOString()
    const s = setupState({ untouched: false })
    s.email.last_received_at = now
    s.email.last_sent_at = now
    s.email.evidence = 'observed'
    const page = await open(s)
    expect(page.find('[data-test="setup-bring-it"]').exists()).toBe(false)
    const status = page.find('[data-test="setup-email-status"]').text()
    expect(status).toContain('setup-email-last-message')
    expect(status).toContain('setup-email-last-reply')
  })

  it('counts staff and the invites waiting', async () => {
    const s = setupState()
    s.team = { staff_count: 4, staff: [], pending_invites: 1, oldest_invite_at: '2026-12-07T00:00:00Z' }
    const page = await open(s)
    expect(value(page, 'team')).toContain('setup-team-with-invites')
  })
})

describe('a link into one section', () => {
  it('marks the section it names', async () => {
    route.hash = '#setup-request-form'
    const page = await open(setupState())
    expect(row(page, 'request-form').classes()).toContain('bg-surface-alt')
    expect(row(page, 'team').classes()).not.toContain('bg-surface-alt')
    expect(page.find('[data-test="setup-email"]').classes()).toContain('border-default')
  })
})

describe('when setup cannot be read', () => {
  it('says so instead of drawing empty rows', async () => {
    service.get.mockRejectedValue(new Error('down'))
    wrapper = mountWithProviders(SetupView, {}, {}, [[PiniaColada, {}] as never])
    await flushPromises()
    expect(wrapper.text()).toContain('setup-load-error')
    expect(wrapper.find('[data-test="setup-email"]').exists()).toBe(false)
  })
})
