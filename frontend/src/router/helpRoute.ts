/**
 * Where the app's Help page is, as a link target: its own path, apart from
 * the guest help centre at `/help`. By name, with the active workspace's slug
 * on Cloud, so the navigation is a push the back button can undo.
 */
import type { RouteLocationRaw } from 'vue-router'
import { getWorkspaceRouting } from '@nosdesk/core/services/instanceConfig'
import { activeWorkspaceSlug } from '@/services/activeWorkspace'

export const HELP_PATH = '/help-and-feedback'

export function helpLocation(): RouteLocationRaw {
  const slug = getWorkspaceRouting() === 'path' ? activeWorkspaceSlug() : null
  return slug ? { name: 'help', params: { workspace: slug } } : { name: 'help' }
}

