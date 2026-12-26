import { beforeEach, describe, expect, it, vi } from 'vitest'

// The app's links go to the Help page by name, with the workspace slug on
// Cloud. The guest help centre keeps /help.

let routing: 'host' | 'path' = 'host'
let slug: string | null = null
vi.mock('@nosdesk/core/services/instanceConfig', () => ({
  getWorkspaceRouting: () => routing,
}))
vi.mock('@/services/activeWorkspace', () => ({
  activeWorkspaceSlug: () => slug,
}))

import { helpLocation } from '@/router/helpRoute'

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
})
