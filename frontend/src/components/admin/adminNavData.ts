/**
 * The admin index and sidebar's view of the settings registry
 * (`settingsRegistry.ts`): its entries in their groups, narrowed to what a
 * role on this deployment may see, and searched.
 */
import { activeWorkspaceSlug } from '@/services/activeWorkspace'
import { SETTINGS_ENTRIES, SETTINGS_GROUPS, type SettingsEntry, type SettingsGroupKey } from './settingsRegistry'

export type AdminNavItem = SettingsEntry

export interface AdminNavGroup {
  key: SettingsGroupKey
  labelKey: string
  items: AdminNavItem[]
}

/** Every registry entry in its group, groups in registry order. */
export const adminNavGroups: AdminNavGroup[] = SETTINGS_GROUPS.map((group) => ({
  key: group.key,
  labelKey: group.labelKey,
  items: SETTINGS_ENTRIES.filter((entry) => entry.group === group.key),
}))

/** Get all nav items as a flat array */
export const allAdminNavItems = adminNavGroups.flatMap(g => g.items);

/**
 * Restrict nav groups to what a role may see on this deployment. Admins see
 * everything except platform-tier items (unless they're also a platform
 * admin); the standalone audit_reviewer role sees only items flagged
 * `auditReviewerAllowed`. Empty groups are dropped.
 */
export function filterAdminNavGroupsForRole(
  groups: AdminNavGroup[],
  opts: {
    isAdmin: boolean;
    isAuditReviewer: boolean;
    isPlatformAdmin: boolean;
    isHosted?: boolean;
    isOwner?: boolean;
    controlPlaneUrl?: string;
  },
): AdminNavGroup[] {
  const deployment = opts.isHosted ? 'hosted' : 'self_hosted';
  groups = groups
    .map(group => {
      const hostedLabelKey = SETTINGS_GROUPS.find(g => g.key === group.key)?.hostedLabelKey;
      return {
        ...group,
        labelKey: opts.isHosted && hostedLabelKey ? hostedLabelKey : group.labelKey,
        items: group.items
          .filter(i =>
            (i.deployment === 'both' || i.deployment === deployment) &&
            (!i.ownerOnly || opts.isOwner) &&
            (!i.controlPlanePath || !!opts.controlPlaneUrl)
          )
          .map(i =>
            opts.isHosted && i.hostedDescriptionKey ? { ...i, descriptionKey: i.hostedDescriptionKey } : i
          ),
      };
    })
    .filter(group => group.items.length > 0);
  if (opts.isAdmin) {
    if (opts.isPlatformAdmin) return groups;
    // A per-workspace admin who isn't a platform operator: hide cross-tenant
    // operator tools.
    return groups
      .map(group => ({ ...group, items: group.items.filter(i => i.tier !== 'platform') }))
      .filter(group => group.items.length > 0);
  }
  if (opts.isAuditReviewer) {
    return groups
      .map(group => ({ ...group, items: group.items.filter(i => i.auditReviewerAllowed) }))
      .filter(group => group.items.length > 0);
  }
  return [];
}

/** Check if a given route path is active for a nav item (handles sub-routes) */
export function isAdminRouteActive(currentPath: string, itemRoute: string | undefined): boolean {
  if (!itemRoute) return false;
  if (currentPath === itemRoute) return true;
  if (currentPath.startsWith(itemRoute + '/')) return true;
  if (itemRoute === '/admin/groups' && /^\/admin\/groups\/[^/]+\/configure/.test(currentPath)) return true;
  return false;
}

/** The new-tab address of an item that leaves the app, or `''`. */
export function adminNavItemHref(
  item: AdminNavItem,
  controlPlaneUrl: string,
  workspaceSlug: string | null = activeWorkspaceSlug(),
): string {
  if (!item.controlPlanePath || !controlPlaneUrl) return '';
  const path = item.controlPlanePath.replace('{workspace}', encodeURIComponent(workspaceSlug ?? ''));
  return `${controlPlaneUrl.replace(/\/$/, '')}${path}`;
}

/**
 * Filter nav groups by a search query. Matches the user-visible
 * translated title and description plus the locale-independent
 * `keywords` list, so a search for "logo" hits Branding regardless
 * of whether the active locale spells the title that way.
 */
export function filterAdminNavGroups(
  groups: AdminNavGroup[],
  query: string,
  translate: (key: string) => string,
): AdminNavGroup[] {
  const q = query.toLowerCase().trim();
  if (!q) return groups;

  return groups
    .map(group => ({
      ...group,
      items: group.items.filter(item =>
        translate(item.titleKey).toLowerCase().includes(q) ||
        translate(item.descriptionKey).toLowerCase().includes(q) ||
        item.keywords.some(k => k.toLowerCase().includes(q))
      )
    }))
    .filter(group => group.items.length > 0);
}
