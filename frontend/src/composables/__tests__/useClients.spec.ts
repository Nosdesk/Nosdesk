import { afterEach, describe, expect, it, vi } from 'vitest'
import { effectScope } from 'vue'
import * as pool from '@nosdesk/core/sync/pool'
import { applyWorkspaceCapabilities, resetWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'

// Client UI is staff's, and waits for the workspace's first client. A
// requester's pool holds their own client and their ticket names it, and
// still nothing of it shows.

const viewer = vi.hoisted(() => ({ staff: true }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: viewer.staff }) }))

import { useClients } from '@/composables/useClients'

function clients() {
  const scope = effectScope()
  const out = scope.run(() => useClients())!
  return { ...out, stop: () => scope.stop() }
}

afterEach(() => {
  pool.reset()
  resetWorkspaceCapabilities()
  viewer.staff = true
})

describe('useClients', () => {
  it('shows nothing until the workspace has a client, but a field that names one', () => {
    const c = clients()
    expect(c.shown.value).toBe(false)
    expect(c.fieldShown(false)).toBe(false)
    expect(c.fieldShown(true)).toBe(true)
    c.stop()
  })

  it('shows client UI to staff once there is a client, live ones offered by name', () => {
    pool.upsert('client', 2, { id: 2, name: 'Bolt Electrical', code: null, archived_at: null, updated_at: '' })
    pool.upsert('client', 1, { id: 1, name: 'acme Freight', code: null, archived_at: null, updated_at: '' })
    pool.upsert('client', 3, { id: 3, name: 'Harbour Cafe', code: null, archived_at: '2026-10-01T00:00:00Z', updated_at: '' })
    const c = clients()
    expect(c.shown.value).toBe(true)
    expect(c.live.value.map((x) => x.name)).toEqual(['acme Freight', 'Bolt Electrical'])
    expect(c.nameOf(3)).toBe('Harbour Cafe')
    c.stop()
  })

  it('shows a requester none of it, though their pool holds their own client', () => {
    viewer.staff = false
    applyWorkspaceCapabilities({ has_clients: true })
    pool.upsert('client', 1, { id: 1, name: 'Acme Freight', code: null, archived_at: null, updated_at: '' })
    const c = clients()
    expect(c.shown.value).toBe(false)
    expect(c.fieldShown(true)).toBe(false)
    c.stop()
  })
})
