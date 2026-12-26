import { afterEach, describe, expect, it, vi } from 'vitest'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'

// Clients: each with what carries its name, counted from the pool; with
// none yet, what a client is and what the first one changes. Staff only.

vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: true }) }))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))

import ClientsView from '@/views/ClientsView.vue'

let wrapper: VueWrapper | null = null

async function mountAt(path = '/clients'): Promise<VueWrapper> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/clients', component: ClientsView },
      { path: '/clients/:id', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()
  wrapper = mountWithProviders(ClientsView, {}, {}, [PiniaColada, router])
  await flushPromises()
  return wrapper
}

const client = (id: number, name: string, extra: Record<string, unknown> = {}) =>
  pool.upsert('client', id, { id, name, code: null, archived_at: null, updated_at: '2026-12-01T00:00:00Z', ...extra })

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  document.body.innerHTML = ''
})

describe('ClientsView', () => {
  it('with no client, says what one is and what the first changes', async () => {
    const w = await mountAt()
    const empty = w.get('[data-testid="clients-empty"]')
    expect(empty.text()).toContain('clients-empty-body')
    expect(empty.text()).toContain('clients-first-note')
    expect(w.find('[data-testid="clients-add"]').exists()).toBe(true)
  })

  it('lists live clients by name with what carries each name', async () => {
    client(2, 'Bolt Electrical')
    client(1, 'Acme Freight', { code: 'ACME' })
    client(5, 'Harbour Cafe', { archived_at: '2026-10-01T00:00:00Z' })
    pool.upsert('site', 11, { id: 11, name: 'Head office', client_id: 1, archived_at: null })
    pool.upsert('site', 12, { id: 12, name: 'Warehouse', client_id: 1, archived_at: null })
    pool.upsert('user', 'u-1', { uuid: 'u-1', name: 'Priya Raman', client_id: 1, deleted_at: null })
    pool.upsert('ticket', 412, { id: 412, number: 412, title: 'Printer', client_id: 1, workflow_state: { id: 2, name: 'Open', category: 'active' } })
    pool.upsert('ticket', 413, { id: 413, number: 413, title: 'Done', client_id: 1, workflow_state: { id: 3, name: 'Done', category: 'done' } })

    const w = await mountAt()
    const rows = w.findAll('[data-testid="clients-row"]')
    expect(rows.map((r) => r.find('span.truncate').text())).toEqual(['Acme Freight', 'Bolt Electrical'])
    expect(rows[0].attributes('href')).toBe('/clients/1')
    // Two sites, one person, no asset, one open ticket (the done one isn't).
    const cells = rows[0].findAll('span.text-right').map((c) => c.text())
    expect(cells).toEqual(['2', '1', '0', '1'])

    await w.get('[data-testid="clients-archived-toggle"]').trigger('click')
    expect(w.findAll('[data-testid="clients-row"]')).toHaveLength(3)
  })

  it('finds a client by its code', async () => {
    client(1, 'Acme Freight', { code: 'ACME' })
    client(2, 'Bolt Electrical')
    const w = await mountAt()
    await w.get('input[data-testid="clients-find"]').setValue('acme')
    expect(w.findAll('[data-testid="clients-row"]')).toHaveLength(1)
    await w.get('input[data-testid="clients-find"]').setValue('zzz')
    expect(w.find('[data-testid="clients-no-match"]').exists()).toBe(true)
  })
})
