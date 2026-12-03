import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { FluentBundle } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import { createPinia } from 'pinia'
import '@/test/mountWithProviders'

// A client's domains: every change is asked of the server first (who would
// join now, who waits for a trusted address, who stays in another client,
// who leaves), its refusals are shown as it words them, and only Save
// writes.

const service = vi.hoisted(() => ({ replaceDomains: vi.fn() }))
const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn(), info: vi.fn() }))
vi.mock('@nosdesk/core/services/clientsService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/clientsService')>()),
  clientsService: service,
}))
vi.mock('@nosdesk/core/stores/toast', () => ({ useToastStore: () => toast }))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))

import ClientDomainsModal from '../ClientDomainsModal.vue'

const stubs = {
  Modal: defineComponent({
    props: { show: Boolean, title: String },
    setup: (_, { slots }) => () => h('div', [slots.default?.(), slots.footer?.()]),
  }),
  FormInput: defineComponent({
    props: { modelValue: String, error: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('div', [
        h('input', {
          'data-testid': 'draft',
          value: props.modelValue,
          onInput: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).value),
        }),
        props.error ? h('p', { 'data-testid': 'draft-error' }, props.error) : null,
      ]),
  }),
}

let wrapper: VueWrapper | null = null

async function open(domains: string[] = ['acmefreight.com.au', 'acme.com']): Promise<VueWrapper> {
  wrapper = mount(ClientDomainsModal, {
    props: { show: true, clientId: 1, clientName: 'Acme Freight', domains },
    global: {
      plugins: [
        createFluentVue({ bundles: [new FluentBundle('en-US', { useIsolating: false })] }),
        createPinia(),
        [PiniaColada, {}] as never,
      ],
      stubs,
    },
  })
  await flushPromises()
  return wrapper
}

async function add(w: VueWrapper, text: string): Promise<void> {
  await w.get('[data-testid="draft"]').setValue(text)
  await w.get('form').trigger('submit')
}

/** The preview runs a moment after the last change. */
async function settle(): Promise<void> {
  await new Promise((r) => setTimeout(r, 350))
  await flushPromises()
}

const listed = (w: VueWrapper) => w.findAll('[data-testid="client-domains-list"] li').map((li) => li.text())
const save = (w: VueWrapper) => w.get('[data-testid="client-domains-save"]')

beforeEach(() => {
  service.replaceDomains.mockImplementation(async (_id: number, domains: string[], preview: boolean) => ({
    domains: domains.map((d) => ({
      domain: d,
      added: d === 'acmelogistics.com',
      joining: d === 'acmelogistics.com' ? 4 : 0,
      waiting: d === 'acmelogistics.com' ? 2 : 0,
      elsewhere: 0,
    })),
    removed: ['acmefreight.com.au', 'acme.com'].filter((d) => !domains.includes(d)),
    leaving: new Set(domains).has('acme.com') ? 0 : 3,
    preview,
  }))
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.clearAllMocks()
})

describe('ClientDomainsModal', () => {
  it('previews an added domain before anything is written, then writes on Save', async () => {
    const w = await open()
    expect(save(w).attributes('disabled')).toBeDefined()
    await add(w, ' @AcmeLogistics.com ')
    await settle()
    expect(service.replaceDomains).toHaveBeenCalledWith(1, ['acmefreight.com.au', 'acme.com', 'acmelogistics.com'], true)
    expect(listed(w)[2]).toContain('acmelogistics.com')
    expect(listed(w)[2]).toContain('clients-domains-joining')
    expect(listed(w)[2]).toContain('clients-domains-waiting')

    await save(w).trigger('click')
    await flushPromises()
    expect(service.replaceDomains).toHaveBeenLastCalledWith(1, ['acmefreight.com.au', 'acme.com', 'acmelogistics.com'], false)
    expect(toast.success).toHaveBeenCalledTimes(1)
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('says how many people a removed domain had brought in leave', async () => {
    const w = await open()
    await w.findAll('[data-testid="client-domains-list"] li button')[1].trigger('click')
    await settle()
    expect(w.get('[data-testid="client-domains-leaving"]').text()).toBe('clients-domains-leaving')
  })

  it('refuses what can’t be a domain before asking the server', async () => {
    const w = await open()
    await add(w, 'acme')
    expect(w.get('[data-testid="draft-error"]').text()).toBe('clients-domains-not-a-domain')
    await settle()
    expect(service.replaceDomains).not.toHaveBeenCalled()
  })

  it('shows the server’s refusal and offers no Save', async () => {
    service.replaceDomains.mockRejectedValue({
      response: { status: 400, data: { error: 'gmail.com is a personal email provider; list your organisation’s own domains' } },
    })
    const w = await open()
    await add(w, 'gmail.com')
    await settle()
    expect(w.text()).toContain('gmail.com is a personal email provider')
    expect(save(w).attributes('disabled')).toBeDefined()
  })
})
