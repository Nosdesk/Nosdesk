import { describe, it, expect } from 'vitest'
import type { RouteMeta } from 'vue-router'
import { canOpenRoute, isGatedRoute, type RouteViewer } from './access'

// The meta /admin/workspaces carries (router/index.ts).
const workspacesConsole = [{ meta: { platformAdminRequired: true } as RouteMeta }]

const viewer = (overrides: Partial<RouteViewer>): RouteViewer => ({
  isAdmin: true,
  isAuditReviewer: false,
  isPlatformAdmin: false,
  ...overrides,
})

describe('platform-admin routes', () => {
  it('turn away a workspace owner or admin without the platform role', () => {
    expect(canOpenRoute(workspacesConsole, viewer({ workspaceRole: 'owner' }))).toBe(false)
    expect(canOpenRoute(workspacesConsole, viewer({ workspaceRole: 'admin' }))).toBe(false)
  })

  it('open for a platform admin', () => {
    expect(canOpenRoute(workspacesConsole, viewer({ isPlatformAdmin: true, workspaceRole: 'admin' }))).toBe(true)
  })
})

// The meta /places carries: staff only, since a requester sees no place.
describe('staff routes', () => {
  const places = [{ meta: { staffRequired: true } as RouteMeta }]

  it('turn away a requester', () => {
    expect(canOpenRoute(places, viewer({ isAdmin: false, isTechnician: false, workspaceRole: 'user' }))).toBe(false)
    expect(canOpenRoute(places, viewer({ isAdmin: false }))).toBe(false)
  })

  it('open for an agent or an admin', () => {
    expect(canOpenRoute(places, viewer({ isAdmin: false, isTechnician: true, workspaceRole: 'agent' }))).toBe(true)
    expect(canOpenRoute(places, viewer({ isTechnician: true, workspaceRole: 'admin' }))).toBe(true)
  })

  it('are gated, so the guard asks', () => {
    expect(isGatedRoute(places)).toBe(true)
  })
})
