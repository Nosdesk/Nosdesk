<script setup lang="ts">
import IconButton from '@/components/common/IconButton.vue'
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import {
  adminNavGroups,
  adminNavItemHref,
  type AdminNavItem,
  filterAdminNavGroupsForRole
} from '@/components/admin/adminNavData';
import { useAuthStore } from '@/stores/auth';
import { getControlPlaneUrl, isHostedDeployment } from '@nosdesk/core/services/instanceConfig';
import { openExternalUrl } from '@/platform';
import Icon from '@/components/common/Icon.vue';
import FinishSettingUp from '@/components/setupFlow/FinishSettingUp.vue';
import SettingsSearchResults from '@/components/settings/search/SettingsSearchResults.vue';
import { useSettingsSearch } from '@/components/settings/search/useSettingsSearch';

const authStore = useAuthStore();
// One search over every setting this person may reach, personal and
// workspace, down to single rows; a result opens its page at the row.
const search = useSettingsSearch();
const searchQuery = search.query;
// Role-filter first, so platform-operator-only tiles stay hidden from
// per-workspace admins.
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
  <div class="flex-1 flex flex-col">
    <div class="flex-1 flex flex-col gap-4 px-4 sm:px-6 py-4 mx-auto w-full max-w-4xl">
      <!-- Header -->
      <div class="mb-2">
        <div class="flex flex-col md:flex-row md:items-center md:justify-between gap-3">
          <div>
            <h1 class="text-xl lg:text-2xl font-bold text-primary">{{ $t('admin-heading') }}</h1>
            <p class="text-secondary text-sm lg:text-base mt-1">{{ $t('admin-index-subtitle') }}</p>
          </div>
          <!-- Tablet: inline search (hidden on phone where it's sticky-bottom, hidden on desktop where sidebar has it) -->
          <div class="hidden md:block lg:hidden w-64 flex-shrink-0">
            <div class="relative">
              <span class="absolute left-3 top-1/2 -translate-y-1/2 text-tertiary inline-flex">
                <Icon name="search" />
              </span>
              <input
                v-model="searchQuery"
                type="text"
                v-bind="search.inputAttrs.value"
                :aria-label="$t('admin-search-placeholder')"
                :placeholder="$t('admin-search-placeholder')"
                class="w-full pl-9 pr-9 py-2 text-sm bg-surface-alt text-primary rounded-lg border border-default focus:ring-1 focus:ring-accent focus:border-accent focus:outline-none placeholder:text-tertiary"
                @keydown="search.onKeydown"
              />
              <IconButton
            v-if="searchQuery"
            :label="$t('common-clear-search')"
            icon="close"
            size="xs"
            class="absolute right-3 top-1/2 -translate-y-1/2"
            @click="searchQuery = ''"
          />
            </div>
          </div>
        </div>
      </div>

      <!-- Searching: settings and pages, best first. -->
      <SettingsSearchResults v-if="search.hasQuery.value" :search="search" />

      <!-- Grouped sections -->
      <div v-else class="flex flex-col gap-5">
        <!-- Setup steps whose real state is still open (setup flow). -->
        <FinishSettingUp />
        <div v-for="group in roleGroups" :key="group.labelKey">
          <h2 class="text-2xs font-semibold uppercase tracking-wider text-tertiary mb-2 px-1">
            {{ $t(group.labelKey) }}
          </h2>
          <div class="bg-surface border border-default rounded-xl overflow-hidden divide-y divide-default">
            <component
              :is="item.route ? RouterLink : 'a'"
              v-for="item in group.items"
              :key="item.route ?? item.controlPlanePath"
              v-bind="item.route ? { to: item.route } : { href: hrefOf(item), target: '_blank', rel: 'noopener' }"
              class="flex items-center gap-3 px-4 py-3.5 hover:bg-surface-hover transition-colors group"
              @click="openIfExternal(item, $event)"
            >
              <div
                class="flex-shrink-0 h-9 w-9 rounded-lg flex items-center justify-center bg-accent/15 text-accent-on-tint"
              >
                <Icon :name="item.icon" size="md" />
              </div>
              <div class="flex-1 min-w-0">
                <h3 class="text-sm font-medium text-primary">{{ $t(item.titleKey) }}</h3>
                <p class="text-xs text-secondary mt-0.5 line-clamp-1">{{ $t(item.descriptionKey) }}</p>
              </div>
              <span class="text-tertiary group-hover:text-secondary transition-colors flex-shrink-0 inline-flex">
                <Icon :name="item.route ? 'chevronRight' : 'openExternal'" />
              </span>
            </component>
          </div>
        </div>
      </div>
    </div>

    <!-- Search pinned to bottom on phone only; tablet has inline search, desktop has sidebar search -->
    <div class="sticky bottom-0 bg-app border-t border-default px-4 sm:px-6 py-3 md:hidden">
      <div class="relative max-w-4xl mx-auto">
        <span class="absolute left-3 top-1/2 -translate-y-1/2 text-tertiary inline-flex">
          <Icon name="search" />
        </span>
        <input
          v-model="searchQuery"
          type="text"
          v-bind="search.inputAttrs.value"
          :aria-label="$t('admin-search-placeholder')"
          :placeholder="$t('admin-search-placeholder')"
          class="w-full pl-9 pr-9 py-2.5 text-sm bg-surface text-primary rounded-xl border border-field focus:ring-1 focus:ring-accent focus:border-accent focus:outline-none placeholder:text-tertiary"
          @keydown="search.onKeydown"
        />
        <IconButton
            v-if="searchQuery"
            :label="$t('common-clear-search')"
            icon="close"
            size="xs"
            class="absolute right-3 top-1/2 -translate-y-1/2"
            @click="searchQuery = ''"
          />
      </div>
    </div>
  </div>
</template>
