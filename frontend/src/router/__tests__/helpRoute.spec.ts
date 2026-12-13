import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { RouteLocationNormalized } from 'vue-router'

// Two pages share the bare /help: the guest help centre and the app's Help
// page. Signed in, the app's links go to the Help page by name, with the
// workspace slug on Cloud, and a typed /help is sent on to it.

let routing: 'host' | 'path' = 'host'
let slug: string | null = null
vi.mock('@nosdesk/core/services/instanceConfig', () => ({
  getWorkspaceRouting: () => routing,
}))
vi.mock('@/services/activeWorkspace', () => ({
  activeWorkspaceSlug: () => slug,
}))

import { dispatchHelp, helpLocation } from '@/router/helpRoute'

const typed = { query: { q: 'mail' }, hash: '#top' } as unknown as RouteLocationNormalized

describe('the Help page location', () => {
  beforeEach(() => {
    routing = 'host'
    slug = null
  })

  it('self-hosted, is the Help page by name', () => {
    expect(helpLocation()).toEqual({ name: 'help' })
  })

  it('on Cloud, carries the workspace slug', () => {
    routing = 'path'
    slug = 'acme'
    expect(helpLocation()).toEqual({ name: 'help', params: { workspace: 'acme' } })
  })

  it('keeps a guest on the help centre', () => {
    expect(dispatchHelp(typed, false)).toBe(true)
  })

  it('sends a signed-in person on to the Help page, keeping the query and hash', () => {
    routing = 'path'
    slug = 'acme'
    expect(dispatchHelp(typed, true)).toEqual({
      name: 'help',
      params: { workspace: 'acme' },
      query: { q: 'mail' },
      hash: '#top',
      replace: true,
    })
  })
})
