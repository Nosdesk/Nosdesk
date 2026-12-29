<script setup lang="ts">
/**
 * The Settings layout: one sidebar for the person's own pages ("You",
 * `/settings/<section>`) and the workspace's (`/admin/*`), the Settings home
 * at `/settings`, and on phones a bar back to that home.
 */
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import { workspacePath } from '@/router/workspaceRouting';
import { useFluent } from 'fluent-vue';
import AdminSidebar from '@/components/admin/AdminSidebar.vue';
import Icon from '@/components/common/Icon.vue';
import { allAdminNavItems, isAdminRouteActive } from '@/components/admin/adminNavData';
import { useSettingTarget } from '@/composables/useSettingTarget';
import { PERSONAL_PAGES, personalRoute } from '@/components/settings/search/settingsIndex';

const route = useRoute();
const fluent = useFluent();

// Index-page check via the named route, not a string compare.
// The router resolves trailing slashes, query strings, hashes, and
// future path renames into the same `route.name`, so a name check
// is more robust than a path compare.
const isIndexPage = computed(() => route.name === 'settings-home');

const personalItems = PERSONAL_PAGES.map((page) => ({
  route: personalRoute(page.tab),
  titleKey: `settings-tab-${page.tab}`,
}));

// Current active nav item for the mobile breadcrumb
const activeItem = computed(() => {
  const here = workspacePath(route);
  return [...personalItems, ...allAdminNavItems].find((item) => isAdminRouteActive(here, item.route));
});

const activeItemTitle = computed(() =>
  activeItem.value ? fluent.$t(activeItem.value.titleKey) : ''
);

// A settings link with a row in its hash (`/admin/regional#regional-currency`)
// lands on that row and marks it.
useSettingTarget();

// The page is keyed without its hash: moving to another row on the same page
// scrolls there instead of mounting the page again (and losing a draft).
const pageKey = (fullPath: string) => fullPath.split('#')[0];
</script>

<template>
  <div class="flex flex-col lg:flex-row h-full">
    <AdminSidebar />

    <!-- Below desktop: a bar back to the Settings home on every other page -->
    <div v-if="!isIndexPage" class="lg:hidden border-b border-default bg-app">
      <div class="px-4 sm:px-6 py-2.5 flex items-center gap-2.5">
        <RouterLink
          to="/settings"
          class="flex items-center gap-1.5 text-sm text-secondary hover:text-primary transition-colors"
        >
          <Icon name="arrowLeft" />
          {{ $t('settings-sidebar-heading') }}
        </RouterLink>
        <template v-if="activeItem">
          <Icon name="chevronRight" size="xs" class="text-tertiary flex-shrink-0" />
          <span class="text-sm text-primary font-medium truncate">{{ activeItemTitle }}</span>
        </template>
      </div>
    </div>

    <div class="flex-1 min-w-0 h-full overflow-auto">
      <!-- Inner page transition. The top-level RouterView in
           App.vue keys by the parent route's path, so AdminLayout
           (and its sidebar) stays mounted across admin sub-route
           navigations. The transition here lives on the inner
           RouterView so the *content area* still gets the same
           page fade. Sidebar persists, content swaps. -->
      <RouterView v-slot="{ Component, route: childRoute }">
        <Transition name="page" mode="out-in">
          <component
            :is="Component"
            :key="pageKey(childRoute.fullPath)"
          />
        </Transition>
      </RouterView>
    </div>
  </div>
</template>
