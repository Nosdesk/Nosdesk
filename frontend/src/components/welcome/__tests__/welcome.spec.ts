import { describe, expect, it } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import WelcomeArea from '@/components/welcome/WelcomeArea.vue'
import { mailto, receivingOf } from '@/components/welcome/useWelcome'
import type { Channel } from '@nosdesk/core/services/channelsService'

const channel = (over: Partial<Channel>): Channel => ({
  id: 1,
  provider: 'email_forward',
  name: 'Email',
  enabled: true,
  config: {},
  runtime_state: {},
  created_at: '',
  updated_at: '',
  last_polled_at: null,
  has_credential: false,
  ...over,
})

describe('receivingOf', () => {
  it('has no address when no channel receives mail', () => {
    expect(receivingOf([])).toBeNull()
    expect(receivingOf([channel({ forwarding_address: 'a1@in.example', enabled: false })])).toBeNull()
  })

  it('prefers the managed address, then a mailbox, then a forwarding address', () => {
    const managed = channel({ id: 2, provider: 'email_managed', managed_address: 'support@brightspark.nosdesk.example' })
    const mailbox = channel({ id: 3, provider: 'email_imap', config: { username: 'help@brightspark.example' } })
    const forward = channel({ id: 4, forwarding_address: 'k7q@in.nosdesk.example' })
    expect(receivingOf([forward, mailbox, managed])).toEqual({ kind: 'managed', address: 'support@brightspark.nosdesk.example' })
    expect(receivingOf([forward, mailbox])).toEqual({ kind: 'mailbox', address: 'help@brightspark.example' })
    expect(receivingOf([forward])).toEqual({ kind: 'forward', address: 'k7q@in.nosdesk.example' })
  })

  it('takes a mailbox login only when it is an address', () => {
    expect(receivingOf([channel({ provider: 'email_imap', config: { username: 'helpdesk' } })])).toBeNull()
  })
})

describe('mailto', () => {
  it('addresses the mail and writes nothing in it', () => {
    expect(mailto('support@brightspark.nosdesk.example')).toBe('mailto:support@brightspark.nosdesk.example')
  })
})

function mountArea(props: Record<string, unknown>) {
  const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: { template: '<div />' } }] })
  return mountWithProviders(WelcomeArea, { title: 'Projects', icon: 'project', to: '/projects', holds: 'Tickets grouped', act: 'Start a project', ...props }, {}, [router])
}

// The test bundle carries no catalogue; the area takes its words as props.
describe('WelcomeArea', () => {
  it('opens a line in place for an act that needs a name, and hands the name on', async () => {
    const w = mountArea({ label: 'Project name', finish: 'Start project' })
    await w.get('button').trigger('click')
    const input = w.get('input')
    expect(input.attributes('placeholder')).toBe('Project name')
    await input.setValue('Office move')
    await w.get('form').trigger('submit')
    expect(w.findComponent(WelcomeArea).emitted('make')).toEqual([['Office move']])
  })

  it('runs an act that needs no name at once', async () => {
    const w = mountArea({ act: 'Add an asset' })
    await w.get('button').trigger('click')
    expect(w.findComponent(WelcomeArea).emitted('press')).toHaveLength(1)
    expect(w.find('input').exists()).toBe(false)
  })
})
