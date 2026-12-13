/**
 * Where the app's Help page is, as a link target. By name, so a signed-in
 * person goes straight to the page rather than through the guest help centre
 * that shares the bare `/help` path (see the `public-help` route); on Cloud
 * with the active workspace's slug, so the navigation is a push the back
 * button can undo, not a guard's redirect.
 */
import type { RouteLocationNormalized, RouteLocationRaw } from 'vue-router'
import { getWorkspaceRouting } from '@nosdesk/core/services/instanceConfig'
import { activeWorkspaceSlug } from '@/services/activeWorkspace'

export const HELP_PATH = '/help'

export function helpLocation(): RouteLocationRaw {
  const slug = getWorkspaceRouting() === 'path' ? activeWorkspaceSlug() : null
  return slug ? { name: 'help', params: { workspace: slug } } : { name: 'help' }
}

/**
 * The guest help centre's `beforeEnter`: a signed-in person who reaches the
 * bare `/help` (a bookmark, a typed address, a reload) is sent on to the
 * app's Help page, keeping the query and hash; a guest stays.
 */
export function dispatchHelp(
  to: RouteLocationNormalized,
  signedIn: boolean,
): true | RouteLocationRaw {
  if (!signedIn) return true
  const target = helpLocation() as Exclude<RouteLocationRaw, string>
  return { ...target, query: to.query, hash: to.hash, replace: true }
}
