<script setup lang="ts">
/**
 * The Settings sidebar: the search, then "You" (the person's own pages), then
 * the workspace's groups for those whose role reaches them. One sidebar for
 * personal and workspace settings, so nobody has to guess which of two places
 * holds a setting.
 */
import IconButton from '@/components/common/IconButton.vue'
import { computed } from 'vue';
import { RouterLink, useRoute } from 'vue-router';
import { workspacePath } from '@/router/workspaceRouting';
import {
  adminNavGroups,
  adminNavItemHref,
  type AdminNavItem,
  isAdminRouteActive,
  filterAdminNavGroupsForRole
} from '@/components/admin/adminNavData';
import { useAuthStore } from '@/stores/auth';
import { getControlPlaneUrl, isHostedDeployment } from '@nosdesk/core/services/instanceConfig';
import { openExternalUrl } from '@/platform';
import Icon from '@/components/common/Icon.vue';
import SettingsSearchResults from '@/components/settings/search/SettingsSearchResults.vue';
import { useSettingsSearch } from '@/components/settings/search/useSettingsSearch';
import { PERSONAL_PAGES, personalRoute } from '@/components/settings/search/settingsIndex';

const route = useRoute();
const authStore = useAuthStore();
// Typing replaces the list with results in place, as macOS System Settings
// does: settings and pages, down to single rows.
const search = useSettingsSearch();
const searchQuery = search.query;

// Narrow by role (an audit reviewer only ever sees the audit entry).
const roleGroups = computed(() =>
  filterAdminNavGroupsForRole(adminNavGroups, {
    isAdmin: authStore.isAdmin,
    isAuditReviewer: authStore.isAuditReviewer,
    isPlatformAdmin: authStore.isPlatformAdmin,
    isHosted: isHostedDeployment(),
    isOwner: authStore.isOwner,
    controlPlaneUrl: getControlPlaneUrl()
  })
);


// "You": everyone's own settings, first.
const youItems = PERSONAL_PAGES.map((page) => ({
  route: personalRoute(page.tab),
  titleKey: `settings-tab-${page.tab}`,
  icon: page.icon,
}));

// Nav items are bare app paths; on Cloud the route path starts with the
// workspace slug, so compare the path inside the workspace.
const isActive = (itemRoute: string | undefined) => isAdminRouteActive(workspacePath(route), itemRoute);

// An item that leaves the app (Plan and billing on Cloud) is a real link for
// hover and copy, opened through the platform so the native shell hands it to
// the system browser.
const hrefOf = (item: AdminNavItem) => adminNavItemHref(item, getControlPlaneUrl());
function openIfExternal(item: AdminNavItem, event: MouseEvent) {
  if (item.route) return;
  event.preventDefault();
  void openExternalUrl(hrefOf(item));
}
</script>

<template>
  <aside class="hidden lg:flex lg:flex-col lg:w-64 flex-shrink-0 h-full overflow-y-auto border-r border-default bg-surface">
    <!-- Back to the app -->
    <div class="px-4 pt-4 pb-2">
      <RouterLink
        to="/"
        class="flex items-center gap-2 text-sm text-secondary hover:text-primary transition-colors"
      >
        <Icon name="chevronLeft" />
        {{ $t('admin-back-to-dashboard') }}
      </RouterLink>
    </div>

    <!-- Heading -->
    <div class="px-4 pb-3">
      <h2 class="text-lg font-bold text-primary">{{ $t('settings-sidebar-heading') }}</h2>
    </div>

    <!-- Search -->
    <div class="px-3 pb-3">
      <div class="relative">
        <span class="absolute left-2.5 top-1/2 -translate-y-1/2 text-tertiary inline-flex">
          <Icon name="search" />
        </span>
        <input
          v-model="searchQuery"
          type="text"
          v-bind="search.inputAttrs.value"
          :aria-label="$t('settings-search-placeholder')"
          :placeholder="$t('settings-search-placeholder')"
          class="w-full pl-8 pr-3 py-1.5 text-sm bg-surface-alt text-primary rounded-lg border border-default focus:ring-1 focus:ring-accent focus:border-accent focus:outline-none placeholder:text-tertiary"
          @keydown="search.onKeydown"
        />
        <IconButton
            v-if="searchQuery"
            :label="$t('common-clear-search')"
            icon="close"
            size="xs"
            class="absolute right-2 top-1/2 -translate-y-1/2"
            @click="searchQuery = ''"
          />
      </div>
    </div>

    <!-- Search results, in place of the groups while there is a query. -->
    <div v-if="search.hasQuery.value" class="flex-1 px-2 pb-4 overflow-y-auto">
      <SettingsSearchResults :search="search" compact />
    </div>

    <!-- Nav Groups -->
    <nav v-else class="flex-1 px-2 pb-4 flex flex-col gap-4 overflow-y-auto">
      <div data-test="settings-nav-you">
        <h3 class="px-2 mb-1 text-2xs font-semibold uppercase tracking-wider text-tertiary">
          {{ $t('settings-group-you') }}
        </h3>
        <div class="flex flex-col gap-0.5">
          <RouterLink
            v-for="item in youItems"
            :key="item.route"
            :to="item.route"
            class="flex items-center gap-2.5 px-2.5 py-2 rounded-lg transition-colors duration-150 relative overflow-hidden text-sm"
            :class="[
              isActive(item.route)
                ? 'bg-accent/10 border border-accent text-accent-on-tint font-medium'
                : 'text-secondary hover:bg-surface-hover hover:text-primary border border-transparent'
            ]"
          >
            <div
              v-if="isActive(item.route)"
              class="absolute left-0 top-0 bottom-0 w-1 bg-accent rounded-r"
            ></div>
            <div
              class="flex-shrink-0 h-6 w-6 rounded flex items-center justify-center"
              :class="isActive(item.route) ? 'text-accent' : 'text-secondary'"
            >
              <Icon :name="item.icon" />
            </div>
            <span class="truncate">{{ $t(item.titleKey) }}</span>
          </RouterLink>
        </div>
      </div>
      <div v-for="group in roleGroups" :key="group.labelKey">
        <h3 class="px-2 mb-1 text-2xs font-semibold uppercase tracking-wider text-tertiary">
          {{ $t(group.labelKey) }}
        </h3>
        <div class="flex flex-col gap-0.5">
          <component
            :is="item.route ? RouterLink : 'a'"
            v-for="item in group.items"
            :key="item.route ?? item.controlPlanePath"
            v-bind="item.route ? { to: item.route } : { href: hrefOf(item), target: '_blank', rel: 'noopener' }"
            @click="openIfExternal(item, $event)"
            class="flex items-center gap-2.5 px-2.5 py-2 rounded-lg transition-colors duration-150 relative overflow-hidden text-sm"
            :class="[
              isActive(item.route)
                ? 'bg-accent/10 border border-accent text-accent-on-tint font-medium'
                : 'text-secondary hover:bg-surface-hover hover:text-primary border border-transparent'
            ]"
          >
            <div
              v-if="isActive(item.route)"
              class="absolute left-0 top-0 bottom-0 w-1 bg-accent rounded-r"
            ></div>
            <div
              class="flex-shrink-0 h-6 w-6 rounded flex items-center justify-center"
              :class="isActive(item.route) ? 'text-accent' : 'text-secondary'"
            >
              <Icon :name="item.icon" />
            </div>
            <span class="truncate">{{ $t(item.titleKey) }}</span>
            <Icon v-if="!item.route" name="openExternal" size="sm" class="ml-auto flex-shrink-0 text-tertiary" />
          </component>
        </div>
      </div>
    </nav>
  </aside>
</template>
