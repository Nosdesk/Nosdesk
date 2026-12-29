<script setup lang="ts">
import { personName } from '@nosdesk/core/utils/personName';
import { ref, watch, onMounted, computed } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useFluent } from 'fluent-vue';
import { useUserProfileBundle } from '@/composables/useUserProfileBundle';
import { useAuthStore } from '@/stores/auth';
import { useBrandingStore } from '@/stores/branding';
import { useToastStore } from '@nosdesk/core/stores/toast';
import BackButton from '@/components/common/BackButton.vue';
import Callout from '@/components/common/Callout.vue';
import Spinner from '@/components/common/Spinner.vue';
import Icon from '@/components/common/Icon.vue';
import type { IconName } from '@/components/common/icons';
import Button from '@/components/common/Button.vue';
import Modal from '@/components/Modal.vue';
import SectionCard from '@/components/common/SectionCard.vue';
import {
  UserProfileCard,
  AppearanceSettings,
  LocalizationSettings,
  DisplayCurrencySettings,
  NotificationSettings,
  SecuritySettings,
  MFASettings,
  AuthMethodsSettings,
  PasskeySettings,
  SessionsSettings
} from '@/components/settings';
import UserEmailsCard from '@/components/settings/UserEmailsCard.vue';
import NosdeskAccountCard from '@/components/identity/NosdeskAccountCard.vue';
import WorkspaceNameCard from '@/components/identity/WorkspaceNameCard.vue';
import userService from '@/services/userService';
import workspacesService from '@nosdesk/core/services/workspacesService';
import type { User } from '@/services/userService';
import { effectiveRole, rolesFromTier, type UserRole } from '@nosdesk/core/types/user';
import {
  isHostedDeploymentRef,
  isIdentityExternallyManaged,
} from '@nosdesk/core/services/instanceConfig';
import type { Group } from '@nosdesk/core/types/group';
import { workspaceSlugOf } from '@/router/workspaceRouting';
import apiClient from '@nosdesk/core/apiClient';
import ConfirmIdentity from '@/components/auth/ConfirmIdentity.vue';
import PersonErasureSection from '@/components/settings/PersonErasureSection.vue';
import FinishSettingUp from '@/components/setupFlow/FinishSettingUp.vue';
import SettingsSearchResults from '@/components/settings/search/SettingsSearchResults.vue';
import { useSettingsSearch } from '@/components/settings/search/useSettingsSearch';
import { settingTargetRequests, useSettingTarget } from '@/composables/useSettingTarget';
import { useMobileDetection } from '@/composables/useMobileDetection';
import { useColorFilter } from '@/composables/useColorFilter';
import { errorCode, extractErrorMessage } from '@/utils/errors';

const route = useRoute();
const router = useRouter();
const authStore = useAuthStore();
const fluent = useFluent();
const t = (k: string, args?: Record<string, string | number>) => fluent.$t(k, args);
const toast = useToastStore();
const brandingStore = useBrandingStore();
const { colorFilterStyle } = useColorFilter();

// Global state for notifications. Success messages route through
// the toast store now (see `handleSuccess`); only errors still
// surface inline at the page level.
const error = ref<string | null>(null);

// Check if in admin user management mode (derived synchronously from route)
const targetUserUuid = computed(() => {
  return (route.params.uuid as string) || undefined;
});

const isAdminMode = computed(() => {
  return !!targetUserUuid.value && targetUserUuid.value !== authStore.user?.uuid;
});

// One of the person's own pages inside Settings (`/settings/<section>`): the
// Settings layout around it has the sidebar, the search and the way back, so
// this page shows only its content.
const inSettings = route.name === 'settings-section';

// Initialize activeTab synchronously from route to avoid flash
const routeSection = route.params.section as string | undefined;
const validTabs = ['profile', 'appearance', 'language', 'notifications', 'security'];

// Fallback swatch colour for groups that have no colour set. Group
// colours are arbitrary user data (rendered as hex + alpha), so this is
// a named default rather than a theme token.
const DEFAULT_GROUP_COLOR = '#6366f1';
const activeTab = ref(routeSection && validTabs.includes(routeSection) ? routeSection : 'profile');

// Admin user management state.
// The target user, their groups and what the viewer may change about them
// come from one Pinia Colada query with a reactive key, so switching admin
// targets refetches per user and revisits render instantly from cache.
//
// The user bundle goes through the shared useUserProfileBundle composable
// (single source of truth for the key, query, and include list) so this
// view and UserProfileView can never drift into storing different shapes
// under one cache key again — the bug this replaced was a flat-user query
// here colliding with the profile page's bundle under the same key, which
// surfaced as `targetUser.uuid === undefined` on SPA navigation.
const userProfileBundle = useUserProfileBundle({
  uuid: () => targetUserUuid.value,
  include: ['devices', 'loans', 'groups'],
  enabled: () => isAdminMode.value,
});

// What this viewer may change about the person, as the server decides it.
// Every admin-mode section below gates on this rather than on roles of its
// own, so the page offers exactly what the server will accept.
const editable = computed(() =>
  isAdminMode.value ? userProfileBundle.bundle.value?.editable : undefined,
);

// Local mirror of the loaded admin target user. Seeded from the bundle
// and mutated locally by `updateUserRole` so the role-grid reflects the
// change instantly; a refetch then reconciles with server truth.
const targetUser = ref<User | null>(null);
// Reseed when the admin target uuid changes; otherwise leave the
// local ref alone so role mutations aren't clobbered by background
// revalidations.
const seededUuid = ref<string | undefined>(undefined);
watch(
  [userProfileBundle.bundle, targetUserUuid],
  ([bundle, uuid]) => {
    if (!isAdminMode.value) {
      targetUser.value = null;
      seededUuid.value = undefined;
      return;
    }
    if (!bundle) return;
    if (seededUuid.value === uuid) return;
    targetUser.value = bundle.user;
    seededUuid.value = uuid;
  },
  { immediate: true },
);

// Surface a not-found / load-failure for the admin target user. The
// bundle query throws (rather than returning null) on a missing uuid,
// so a 404 maps to the not-found copy and anything else to load-failed.
watch(userProfileBundle.error, (err) => {
  if (!err || !isAdminMode.value) return;
  console.error('Error loading target user:', err);
  const status = (err as { response?: { status?: number } })?.response?.status;
  error.value = status === 404 ? t('user-profile-not-found') : t('user-profile-load-failed');
  setTimeout(() => router.push('/users'), 2000);
});

const isManagingOtherUser = computed(() => isAdminMode.value && !!targetUser.value);
const loadingTargetUser = computed(
  () => isAdminMode.value && userProfileBundle.isLoading.value,
);

const updatingRole = ref(false);

// Get the current user being edited (either targetUser for admin or authStore.user for self)
const currentUser = computed(() => targetUser.value || authStore.user);

// Hosted staff: their Nosdesk account owns name, photo, email and sign-in, so
// those sections become one read-only account card; role, invitation and
// delete belong to the seat. Everything else here stays the workspace's.
const identityManaged = computed(() => isIdentityExternallyManaged(currentUser.value));
// In hosted, a role above requester is a seat in the Nosdesk account, so the
// in-product role grid has nothing to offer.
const hosted = computed(() => isHostedDeploymentRef.value);

// Their groups in this workspace, from the bundle.
const userGroups = computed<Group[]>(() => userProfileBundle.bundle.value?.groups ?? []);

// Update URL when tab changes without causing navigation.
// Uses history.replaceState to avoid triggering Vue Router's reactivity,
// which would destroy/recreate this component due to :key="viewRoute.path" in App.vue.
const updateURL = (section: string) => {
  // Inside Settings each page is its own route, so the sidebar follows.
  if (inSettings) {
    if (route.params.section !== section) {
      void router.replace({ name: 'settings-section', params: { ...route.params, section } });
    }
    return;
  }
  // Keep the workspace in the address, which replaceState would otherwise
  // drop, so a reload or a copied link opens the same workspace.
  const slug = workspaceSlugOf(route);
  let newPath: string;

  if (targetUserUuid.value) {
    newPath = section === 'profile'
      ? `/users/${targetUserUuid.value}/settings`
      : `/users/${targetUserUuid.value}/settings/${section}`;
  } else {
    newPath = section === 'profile' ? '/profile/settings' : `/profile/settings/${section}`;
  }

  window.history.replaceState(history.state, '', slug ? `/${slug}${newPath}` : newPath);

  // Compose the document title from the tab label and a localized
  // "Settings" suffix. Join order isn't great in every language
  // (French wants "Paramètres du profil" not "Profil Paramètres")
  // but it's the browser-tab title; we accept the rough join here
  // and refine when a translator flags it.
  const tabKey = `settings-tab-${section}`;
  const suffix = fluent.$t('settings-section-suffix');
  const tabLabel = fluent.$t(tabKey);
  const title = section in { profile: 1, appearance: 1, language: 1, notifications: 1, security: 1 }
    ? `${tabLabel} ${suffix}`
    : fluent.$t('settings-sidebar-heading');
  document.title = brandingStore.getPageTitle(title);
};

// Watch for tab changes to update URL
watch(activeTab, (newTab) => {
  updateURL(newTab);
});

// A navigation to another tab of this page (a search result for a setting on
// Security while Appearance is open) arrives as a route change on the same
// mounted page, since tab clicks only replace the address. Follow it.
watch(
  () => [route.params.section, route.hash, settingTargetRequests.value] as const,
  ([section]) => {
    const next = typeof section === 'string' && validTabs.includes(section) ? section : 'profile';
    if (next !== activeTab.value) activeTab.value = next;
  },
);

// Search over everything this person may change: their own settings and,
// for an admin, the workspace's. Own settings only, not someone managed.
const search = useSettingsSearch();
// One results list at a time (the sidebar's or the phone's), so the
// listbox ids the input points at are never doubled.
const { isMobile: narrow } = useMobileDetection('lg');
// `#<anchor>` in the address lands on that row (search results, links).
// Inside Settings the layout does it.
if (!inSettings) useSettingTarget();

// Settings tabs. Language is its own top-level tab rather than
// being buried inside Appearance — locale + timezone aren't a
// visual preference, they're discoverability-critical for any
// non-default-locale user. `labelKey` is a Fluent key the
// template resolves with `$t()`; rendering at template time
// keeps the labels reactive to locale flips without re-running
// this module.
//
// For someone else: Appearance and Language are their account, so they show
// only when the viewer may change it, and Notifications not at all, since
// notification preferences are the person's own and the endpoint only ever
// reads and writes the viewer's.
const settingsTabs = computed<Array<{ id: string; labelKey: string; icon: IconName }>>(() =>
  [
    { id: 'profile', labelKey: 'settings-tab-profile', icon: 'user' as const },
    { id: 'appearance', labelKey: 'settings-tab-appearance', icon: 'paint' as const },
    { id: 'language', labelKey: 'settings-tab-language', icon: 'language' as const },
    { id: 'notifications', labelKey: 'settings-tab-notifications', icon: 'bell' as const },
    { id: 'security', labelKey: 'settings-tab-security', icon: 'shieldCheck' as const },
  ].filter((tab) => {
    if (!isAdminMode.value) return true;
    if (tab.id === 'notifications') return false;
    // Until the person loads, keep the tab the address asked for.
    if (tab.id === 'appearance' || tab.id === 'language') return editable.value?.name ?? true;
    return true;
  }),
);
// A tab that isn't offered for this person falls back to Profile, including
// one a link opened directly.
watch(
  settingsTabs,
  (tabs) => {
    if (!tabs.some((tab) => tab.id === activeTab.value)) activeTab.value = 'profile';
  },
  { immediate: true },
);

// Available roles for admin management. Labels / descriptions are
// `computed` so a locale flip re-renders the role grid without
// re-mounting the section. The `colorClass` stays static because it
// belongs to the design system, not the content layer.
const availableRoles = computed<{ value: UserRole; label: string; colorClass: string; description: string }[]>(() => [
  {
    value: 'user',
    label: t('profile-role-user-label'),
    colorClass: 'bg-surface-hover',
    description: t('profile-role-user-description'),
  },
  {
    value: 'technician',
    label: t('profile-role-technician-label'),
    colorClass: 'bg-accent',
    description: t('profile-role-technician-description'),
  },
  {
    value: 'admin',
    label: t('profile-role-admin-label'),
    colorClass: 'bg-status-error',
    description: t('profile-role-admin-description'),
  },
]);

// Clear the inline error banner after a delay (success messages
// auto-dismiss via the toast store's own timer).
const clearMessages = () => {
  setTimeout(() => {
    error.value = null;
  }, 5000);
};

// Surface child-card success messages as toasts. The earlier silent
// behaviour ("communicated through UI state changes") was the
// "save button appears to do nothing" V1-polish complaint; toasts
// give a brief, brand-correct confirmation without blocking flow.
const handleSuccess = (message: string) => {
  error.value = null;
  if (message) toast.success(message);
};

// The profile card saved a change to the person being managed: keep the
// local copy current, so the header shows it and the card doesn't refill
// from what was first loaded, then refresh the shared bundle.
const handleTargetUpdated = (changes: Partial<User>) => {
  if (!targetUser.value) return;
  targetUser.value = { ...targetUser.value, ...changes };
  void userProfileBundle.refetch();
};

// Handle error messages (inline banner; see G's error UX rule).
const handleError = (message: string) => {
  error.value = message;
  clearMessages();
};

// Initialize from current route on mount
onMounted(async () => {
  // Check if user has completed account setup (for resend invitation feature).
  // Defer until the target user lands; in admin mode the user query may
  // still be in flight on mount, so a watch handles it once data arrives.
  if (isManagingOtherUser.value && targetUser.value) {
    await checkUserSetupStatus();
  }

  // If active tab wasn't set from route, ensure URL matches
  if (!routeSection || !validTabs.includes(routeSection)) {
    updateURL('profile');
  }
});

// In admin mode the target user lands asynchronously from the cache;
// re-run the setup-status probe once it's available.
watch(targetUser, async (u) => {
  if (u && isAdminMode.value) {
    await checkUserSetupStatus();
  }
});


// Effective role tier of the user being managed (for the role-grid
// selection state), derived from the W2 split.
const targetRole = computed<UserRole | null>(() =>
  targetUser.value ? effectiveRole(targetUser.value) : null
);

// Update user role function
const updateUserRole = async (newRole: UserRole) => {
  if (!targetUser.value || !isManagingOtherUser.value || !authStore.isAdmin) {
    console.warn('Unauthorized role update attempt');
    return;
  }

  if (effectiveRole(targetUser.value) === newRole) {
    return; // No change needed
  }

  try {
    updatingRole.value = true;

    // The role is their membership of this workspace, so it goes through the
    // workspace's members (which also guards the last owner). Only a platform
    // admin may set a platform role, through the user route.
    const updated = authStore.isPlatformAdmin
      ? await userService.updateUser(targetUser.value.uuid, { role: newRole })
      : await workspacesService.updateWorkspaceMemberRole(targetUser.value.uuid, {
          role: rolesFromTier(newRole).workspace_role,
        });

    if (updated && targetUser.value) {
      const name = targetUser.value.name;
      // Optimistic local update with the W2 split derived from the picked
      // tier so the role-grid flips instantly...
      targetUser.value = { ...targetUser.value, ...rolesFromTier(newRole) };
      // ...then reconcile the shared bundle from server truth. The
      // seededUuid guard keeps the reseed watch from clobbering the
      // optimistic value before the refetch lands.
      void userProfileBundle.refetch();

      handleSuccess(`Successfully updated ${name}'s role to ${newRole}`);
    }
  } catch (error) {
    console.error('Failed to update user role:', error);
    // Surface the server's reason (e.g. "role does not exist", "user has
    // active tickets") so the operator can act, not retry the same action.
    handleError(extractErrorMessage(error, 'Failed to update user role. Please try again.'));
  } finally {
    updatingRole.value = false;
  }
};

// Resend invitation functionality
const resendingInvitation = ref(false);
const userHasCompletedSetup = ref(true); // Default to true, will be checked on load

// Check if user has completed account setup (has a local auth identity)
const checkUserSetupStatus = async () => {
  // Sign-in methods are readable only to those who may recover them.
  if (!targetUser.value || !editable.value?.credentials) return;

  try {
    const identities = await apiClient.get(`/users/${targetUser.value.uuid}/auth-identities`);
    const hasLocalIdentity = identities.data?.some((identity: { provider_type: string }) =>
      identity.provider_type === 'local'
    );
    userHasCompletedSetup.value = hasLocalIdentity;
  } catch {
    // If unable to check, assume setup complete
    userHasCompletedSetup.value = true;
  }
};

// Resend invitation email
const resendInvitation = async () => {
  if (!targetUser.value) return;

  try {
    resendingInvitation.value = true;
    const result = await userService.resendInvitation(targetUser.value.uuid);

    if (result.success) {
      handleSuccess(`Invitation email sent to ${result.email || targetUser.value.email}`);
    } else {
      handleError(result.message);
    }
  } catch {
    handleError('Failed to resend invitation email');
  } finally {
    resendingInvitation.value = false;
  }
};

// Delete user (admin mode only; self-service deletion goes through an
// administrator). The admin first confirms it's them (ConfirmIdentity).
const showDeleteModal = ref(false);
const deleteError = ref<string | null>(null);
const isDeleting = ref(false);
const deleteIdentity = ref<InstanceType<typeof ConfirmIdentity> | null>(null);
const deleteIdentityReady = ref(false);
const deleteConfirmDisabled = computed(() => isDeleting.value || !deleteIdentityReady.value);

const openDeleteModal = () => {
  deleteError.value = null;
  deleteIdentityReady.value = false;
  showDeleteModal.value = true;
};

const deleteAccount = async () => {
  const userToDelete = currentUser.value;
  if (deleteConfirmDisabled.value || !isAdminMode.value || !userToDelete?.uuid) return;
  isDeleting.value = true;
  deleteError.value = null;
  try {
    // A wrong password or code shows inside ConfirmIdentity; stay open.
    if (!(await deleteIdentity.value?.confirm())) return;
    await userService.deleteUser(userToDelete.uuid);
    showDeleteModal.value = false;
    // Back to the list they were in.
    router.push(
      effectiveRole(userToDelete) === 'user'
        ? { path: '/users', query: { population: 'requesters' } }
        : '/users',
    );
  } catch (error) {
    // Keep the modal open. If the confirmation lapsed meanwhile, the refresh
    // asks for it again.
    deleteError.value =
      errorCode(error) === 'member_elsewhere'
        ? t('user-settings-delete-member-elsewhere')
        : extractErrorMessage(error, t('user-settings-delete-error'));
    void deleteIdentity.value?.refresh();
  } finally {
    isDeleting.value = false;
  }
};

const cancelDelete = () => {
  showDeleteModal.value = false;
  deleteError.value = null;
};
</script>

<template>
  <div class="flex-1 flex flex-col">
    <!-- Navigation and actions bar -->
    <div v-if="!inSettings" class="pt-4 px-4 sm:px-6 flex justify-between items-center">
      <BackButton
        :fallbackRoute="isManagingOtherUser ? `/users/${targetUserUuid}` : '/'"
        :label="isManagingOtherUser ? 'Back to User Profile' : 'Back to Dashboard'"
      />
    </div>

    <!-- Narrow-width tabs. They wrap rather than scroll, so every tab, Security
         included, shows without scrolling the strip. -->
    <div class="lg:hidden bg-app border-b border-default">
      <div v-if="!isAdminMode && !inSettings" class="px-4 sm:px-6 pt-3 flex flex-col gap-3">
        <div class="relative">
          <span class="absolute left-3 top-1/2 -translate-y-1/2 text-tertiary inline-flex">
            <Icon name="search" />
          </span>
          <input
            v-model="search.query.value"
            type="text"
            v-bind="search.inputAttrs.value"
            :aria-label="$t('settings-search-placeholder')"
            :placeholder="$t('settings-search-placeholder')"
            class="w-full pl-9 pr-3 py-2.5 text-sm bg-surface text-primary rounded-xl border border-field focus:ring-1 focus:ring-accent focus:border-accent focus:outline-none placeholder:text-tertiary"
            data-test="settings-search-input"
            @keydown="search.onKeydown"
          />
        </div>
        <SettingsSearchResults v-if="narrow" :search="search" />
      </div>
      <div class="flex flex-wrap gap-2 px-4 sm:px-6 py-2">
        <button
          type="button"
          v-for="tab in settingsTabs"
          :key="tab.id"
          @click="activeTab = tab.id"
          class="flex items-center gap-2 px-3 py-2 rounded-lg transition-all whitespace-nowrap min-h-[40px]"
          :class="[
            activeTab === tab.id
              ? 'bg-accent/10 border border-accent text-accent-on-tint font-medium'
              : 'bg-surface border border-subtle text-secondary hover:bg-surface-hover hover:text-primary active:scale-95'
          ]"
        >
          <Icon :name="tab.icon" />
          <span class="text-sm">{{ $t(tab.labelKey) }}</span>
        </button>
      </div>
    </div>

    <div class="flex flex-col gap-4 px-4 sm:px-6 py-4 mx-auto w-full max-w-7xl flex-1">
      <!-- Page Header -->
      <div class="mb-2 sm:mb-6">
        <div v-if="loadingTargetUser" class="flex items-center gap-3 text-accent">
          <Spinner size="md" />
          <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ $t('settings-loading-user') }}</h1>
        </div>
        <div v-else-if="isManagingOtherUser && targetUser">
          <div class="flex flex-col sm:flex-row items-start sm:items-center gap-3 mb-2">
            <div class="w-9 h-9 rounded-lg flex items-center justify-center flex-shrink-0 bg-accent/15 text-accent-on-tint">
              <Icon name="settings" size="md" />
            </div>
            <div class="min-w-0 flex-1 overflow-hidden">
              <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ $t('settings-user-heading') }}</h1>
              <i18n :path="targetUser.email ? 'user-settings-managing' : 'user-settings-managing-no-email'" tag="p" class="text-sm sm:text-base text-secondary">
                <template #name><span class="text-accent font-medium break-words">{{ personName(targetUser) }}</span></template>
                <template #email><span class="text-tertiary break-all">{{ targetUser.email }}</span></template>
              </i18n>
            </div>
          </div>
        </div>
        <h1 v-else-if="inSettings" class="text-xl sm:text-2xl font-bold text-primary">{{ $t(`settings-tab-${activeTab}`) }}</h1>
        <div v-else>
          <h1 class="text-xl sm:text-2xl font-bold text-primary">{{ $t('settings-sidebar-heading') }}</h1>
          <p class="text-sm sm:text-base text-secondary mt-1 sm:mt-2">
            {{ $t('settings-subtitle') }}
          </p>
        </div>
      </div>

      <!-- Setup steps whose real state is still open (setup flow). Your own
           settings only, not someone you manage. -->
      <FinishSettingUp v-if="!isAdminMode && !inSettings && !search.hasQuery.value" />

      <!-- Error messages only -->
      <div v-if="error" class="p-3 sm:p-4 bg-status-error-muted text-status-error rounded-lg text-sm sm:text-base border border-status-error/50">
        {{ error }}
      </div>

      <!-- Main content -->
      <div class="flex flex-col lg:flex-row gap-4 lg:gap-6">
        <!-- Desktop Sidebar Navigation -->
        <aside v-if="!inSettings" class="hidden lg:block lg:w-64 flex-shrink-0">
          <div class="sticky top-4">
            <SectionCard content-padding="p-2">
              <template #title>{{ $t('settings-sidebar-heading') }}</template>
              <div v-if="!isAdminMode" class="px-1 pb-2">
                <div class="relative">
                  <span class="absolute left-2.5 top-1/2 -translate-y-1/2 text-tertiary inline-flex">
                    <Icon name="search" />
                  </span>
                  <input
                    v-model="search.query.value"
                    type="text"
                    v-bind="search.inputAttrs.value"
                    :aria-label="$t('settings-search-placeholder')"
                    :placeholder="$t('settings-search-placeholder')"
                    class="w-full pl-8 pr-3 py-1.5 text-sm bg-surface-alt text-primary rounded-lg border border-default focus:ring-1 focus:ring-accent focus:border-accent focus:outline-none placeholder:text-tertiary"
                    @keydown="search.onKeydown"
                  />
                </div>
              </div>
              <div v-if="!isAdminMode && search.hasQuery.value && !narrow" class="px-1 pb-1">
                <SettingsSearchResults :search="search" compact />
              </div>
              <nav v-else class="flex flex-col gap-1">
              <button
                type="button"
                v-for="tab in settingsTabs"
                :key="tab.id"
                @click="activeTab = tab.id"
                class="rounded-lg transition-colors duration-200 flex items-center gap-3 relative overflow-hidden px-3 py-2.5"
                :class="[
                  activeTab === tab.id
                      ? 'bg-accent/10 border border-accent text-accent-on-tint font-medium'
                      : 'text-secondary hover:bg-surface-hover hover:text-primary border border-transparent'
                ]"
              >
                <!-- Active indicator bar -->
                <div
                  v-if="activeTab === tab.id"
                  class="absolute left-0 top-0 bottom-0 w-1 bg-accent rounded-r"
                ></div>

                <Icon :name="tab.icon" class="flex-shrink-0" />
                <span class="text-sm whitespace-nowrap">{{ $t(tab.labelKey) }}</span>
              </button>
            </nav>
            </SectionCard>
          </div>
        </aside>

        <!-- Content Area -->
        <div class="flex-1 min-w-0">
          <!-- Loading skeleton while admin target user data is being fetched -->
          <div v-if="loadingTargetUser" class="flex flex-col gap-4">
            <div v-for="i in 3" :key="i" class="bg-surface rounded-xl border border-default overflow-hidden">
              <div class="px-4 py-3 bg-surface-alt border-b border-default">
                <div class="h-5 w-40 bg-surface-hover rounded animate-pulse"></div>
                <div class="h-4 w-64 bg-surface-hover rounded animate-pulse mt-2"></div>
              </div>
              <div class="p-6">
                <div class="h-12 bg-surface-hover rounded-lg animate-pulse"></div>
              </div>
            </div>
          </div>

          <template v-else>
          <!-- Profile Tab -->
          <div v-if="activeTab === 'profile'" class="flex flex-col gap-6">
            <NosdeskAccountCard v-if="identityManaged && currentUser" :user="currentUser" />
            <Callout v-else-if="editable?.account_locked === 'member_elsewhere'" severity="info">
              {{ t('user-settings-account-member-elsewhere', { name: currentUser?.name ?? '' }) }}
            </Callout>
            <Callout v-else-if="editable?.account_locked === 'administrator'" severity="info">
              {{ t('user-settings-account-administrator', { name: currentUser?.name ?? '' }) }}
            </Callout>
            <UserProfileCard
              data-setting-anchor="profile-details"
              :user="currentUser ?? undefined"
              :can-edit="!isAdminMode || !!editable?.name"
              :show-editable-fields="true"
              :show-signature="!isAdminMode"
              :identity-locked="identityManaged"
              @success="handleSuccess"
              @updated="handleTargetUpdated"
              @error="handleError"
            />

            <WorkspaceNameCard
              v-if="hosted && !isAdminMode && currentUser?.uuid"
              :uuid="currentUser.uuid"
              @success="handleSuccess"
              @error="handleError"
            />

            <!-- Email Addresses Management -->
            <UserEmailsCard
              data-setting-anchor="profile-emails"
              v-if="currentUser?.uuid && (isAdminMode ? editable?.emails : !identityManaged)"
              :user-uuid="currentUser.uuid"
              :can-edit="true"
              @success="handleSuccess"
              @error="handleError"
            />

            <!-- Groups Card (admin mode only) -->
            <SectionCard v-if="isAdminMode && editable?.groups" content-padding="p-4 sm:p-6">
              <template #leading>
                <span class="text-accent inline-flex"><Icon name="team" /></span>
              </template>
              <template #title>{{ t('user-settings-groups-title') }}</template>
              <template #headerActions>
                <router-link
                  to="/admin/groups"
                  class="text-2xs font-medium text-accent hover:underline whitespace-nowrap inline-flex items-center gap-1"
                >
                  <Icon name="settings" size="xs" />
                  Manage Groups
                </router-link>
              </template>

              <div>
                <!-- Empty state -->
                <p v-if="userGroups.length === 0" class="text-sm text-secondary">
                  This user is not a member of any groups.
                </p>

                <!-- Groups list -->
                <div v-else class="flex flex-wrap gap-2">
                  <router-link
                    v-for="group in userGroups"
                    :key="group.id"
                    :to="`/groups/${group.uuid}`"
                    class="inline-flex items-center gap-2 px-3 py-1.5 rounded-lg text-sm font-medium cursor-pointer hover:opacity-80 transition-opacity"
                    :style="{
                      backgroundColor: (group.color || DEFAULT_GROUP_COLOR) + '20',
                      color: group.color || DEFAULT_GROUP_COLOR,
                      ...colorFilterStyle
                    }"
                  >
                    <Icon name="team" />
                    {{ group.name }}
                  </router-link>
                </div>
              </div>
            </SectionCard>

            <!-- Admin Role Management Card -->
            <SectionCard v-if="isManagingOtherUser && authStore.isAdmin && targetUser && !identityManaged && !hosted" content-padding="p-4 sm:p-6">
              <template #leading>
                <Icon name="shieldCheck" class="text-status-warning-ui flex-shrink-0" />
              </template>
              <template #title>{{ t('user-settings-role-management-title') }}</template>

              <div>
                <div class="flex flex-col gap-5">
                  <!-- Role selection grid. Auto-fit wrapping rather than
                       fixed breakpoint columns: cards hold a 11rem floor
                       and reflow 1 -> 2 -> 3 up as width allows, so they
                       never get crushed or clipped on narrow/landscape
                       phones the way `sm:grid-cols-3` did. -->
                  <div class="grid grid-cols-[repeat(auto-fit,minmax(11rem,1fr))] gap-3">
                    <button
                      type="button"
                      v-for="role in availableRoles"
                      :key="role.value"
                      @click="updateUserRole(role.value)"
                      :disabled="updatingRole || targetRole === role.value"
                      class="group p-4 rounded-xl border-2 transition-all text-left min-w-0"
                      :class="[
                        targetRole === role.value
                          ? 'border-accent bg-accent/10'
                          : 'border-transparent bg-surface-alt hover:bg-surface-hover hover:border-default',
                        updatingRole ? 'opacity-50 cursor-not-allowed' : 'cursor-pointer'
                      ]"
                    >
                      <div class="flex items-start justify-between gap-2 mb-2">
                        <div class="flex items-center gap-2.5">
                          <div
                            class="w-2.5 h-2.5 rounded-full flex-shrink-0"
                            :class="role.colorClass"
                          ></div>
                          <span class="font-semibold text-primary text-sm">{{ role.label }}</span>
                        </div>
                        <Icon
                          v-if="targetRole === role.value"
                          name="check"
                          size="md"
                          class="text-accent-ui flex-shrink-0"
                        />
                      </div>
                      <p class="text-xs text-secondary leading-relaxed">{{ role.description }}</p>
                    </button>
                  </div>

                  <!-- Warning notice -->
                  <div class="flex items-start gap-3 p-3 bg-status-warning/10 border border-status-warning/30 rounded-lg">
                    <Icon name="info" size="md" class="text-status-warning-ui flex-shrink-0 mt-0.5" />
                    <p class="text-sm text-secondary">
                      Role changes take effect immediately. The user may need to refresh their session to see updated permissions.
                    </p>
                  </div>
                </div>
              </div>
            </SectionCard>

            <!-- Account Setup Card (Admin only, for users who haven't completed setup) -->
            <SectionCard
              v-if="isManagingOtherUser && authStore.isAdmin && targetUser && !userHasCompletedSetup && !identityManaged"
              content-padding="p-4 sm:p-6"
            >
              <template #leading>
                <span class="text-accent inline-flex"><Icon name="email" /></span>
              </template>
              <template #title>{{ t('user-settings-account-setup-title') }}</template>
              <template #headerActions>
                <span class="text-2xs px-2 py-0.5 bg-status-warning/20 text-status-warning rounded-full font-medium">{{ t('user-settings-account-setup-pending') }}</span>
              </template>

              <div>
                <div class="flex flex-col gap-4">
                  <!-- Status banner -->
                  <div class="flex items-start gap-3 p-4 bg-status-warning/10 border border-status-warning/30 rounded-lg">
                    <Icon name="clock" size="md" class="text-status-warning-ui flex-shrink-0" />
                    <div class="flex flex-col gap-1">
                      <p class="text-sm font-medium text-status-warning">{{ t('user-settings-invitation-pending') }}</p>
                      <p class="text-xs text-status-warning">
                        {{ targetUser.name }} has not yet set up their account. You can resend the invitation email with a new setup link.
                      </p>
                    </div>
                  </div>

                  <!-- Resend invitation action -->
                  <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                    <div class="flex-1">
                      <h3 class="text-base font-medium text-primary">{{ t('user-settings-resend-invitation-title') }}</h3>
                      <p class="text-sm text-secondary">
                        Send a new invitation email to <span class="text-primary font-medium">{{ targetUser.email }}</span> with a secure link to set up their password.
                      </p>
                    </div>
                    <Button
                      icon="email"
                      :loading="resendingInvitation"
                      @click="resendInvitation"
                    >
                      {{ resendingInvitation ? 'Sending...' : 'Resend Invitation' }}
                    </Button>
                  </div>

                  <!-- Info notice -->
                  <p class="text-xs text-tertiary">
                    The invitation link expires in 7 days. Any previous invitation links will be invalidated when a new one is sent.
                  </p>
                </div>
              </div>
            </SectionCard>
          </div>

          <!-- Appearance Tab -->
          <div v-if="activeTab === 'appearance'">
            <AppearanceSettings
              :target-user-uuid="targetUserUuid"
              :target-user-theme="targetUser?.theme"
              @success="handleSuccess"
              @error="handleError"
            />
          </div>

          <!-- Language Tab -->
          <div v-if="activeTab === 'language'" class="flex flex-col gap-4">
            <LocalizationSettings
              :target-user-uuid="targetUserUuid"
              :target-locale="targetUser?.locale"
              :target-timezone="targetUser?.timezone"
              @success="handleSuccess"
              @updated="handleTargetUpdated"
              @error="handleError"
            />
            <!-- One's own: it shapes how this person reads totals. -->
            <DisplayCurrencySettings
              v-if="!isAdminMode"
              data-setting-anchor="language-currency"
              @success="handleSuccess"
              @error="handleError"
            />
          </div>

          <!-- Notifications Tab -->
          <div v-if="activeTab === 'notifications'">
            <NotificationSettings
              :target-user-uuid="targetUserUuid"
              @success="handleSuccess"
              @error="handleError"
            />
          </div>

          <!-- Security Tab -->
          <div v-if="activeTab === 'security'" class="flex flex-col gap-4">
            <NosdeskAccountCard
              v-if="identityManaged && currentUser"
              :user="currentUser"
              scope="security"
            />
            <!-- Someone else's sign-in: only for an admin who may recover it
                 (self-hosted, and only for someone in no other workspace). -->
            <template v-else-if="!isAdminMode || editable?.credentials">
            <div data-setting-anchor="security-password">
              <SecuritySettings
                :target-user-uuid="targetUserUuid"
                @success="handleSuccess"
                @error="handleError"
              />
            </div>
            <div data-setting-anchor="security-two-factor">
              <MFASettings
                :target-user-uuid="targetUserUuid"
                @success="handleSuccess"
                @error="handleError"
              />
            </div>
            <div data-setting-anchor="security-passkeys">
              <PasskeySettings
                :target-user-uuid="targetUserUuid"
                @success="handleSuccess"
                @error="handleError"
              />
            </div>
            <div data-setting-anchor="security-sign-in-methods">
              <AuthMethodsSettings
                :target-user-uuid="targetUserUuid"
                @success="handleSuccess"
                @error="handleError"
              />
            </div>
            </template>

            <!-- Active sessions: self-only. The /auth/sessions
                 endpoints resolve the user from the JWT, so this card
                 can't show another user's sessions in admin mode. -->
            <div v-if="!isAdminMode" data-setting-anchor="security-sessions">
              <SessionsSettings
                @success="handleSuccess"
                @error="handleError"
              />
            </div>

            <!-- Delete user: admins only. Self-service deletion goes through
                 an administrator; hosted staff use their Nosdesk account. The
                 server refuses to delete an administrator, so say how instead. -->
            <p v-if="isAdminMode && !identityManaged && targetRole === 'admin'" class="text-sm text-secondary">
              {{ t('user-settings-delete-admin-hint') }}
            </p>
            <p
              v-else-if="isAdminMode && editable?.account_locked === 'member_elsewhere'"
              class="text-sm text-secondary"
            >
              {{ t('user-settings-delete-member-elsewhere') }}
            </p>
            <Callout v-else-if="isAdminMode && editable?.lifecycle" severity="error">
              <template #header>
                <p class="font-medium text-primary">{{ t('user-settings-danger-zone-title') }}</p>
                <p class="text-secondary mt-0.5">{{ t('user-settings-danger-zone-subtitle') }}</p>
              </template>

              <div class="p-6">
                <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                  <div class="flex-1 flex flex-col gap-1">
                    <h3 class="text-base font-medium text-primary">
                      {{ t('user-settings-delete-user-title') }}
                    </h3>
                    <p class="text-sm text-secondary">
                      {{ t('user-settings-delete-user-description', { name: currentUser?.name ?? '' }) }}
                    </p>
                  </div>
                  <Button variant="danger" icon="trash" @click="openDeleteModal">
                    {{ t('user-settings-delete-button') }}
                  </Button>
                </div>
              </div>
            </Callout>
            <p v-else-if="!isAdminMode && !identityManaged" class="text-sm text-secondary">
              {{ t('user-settings-delete-self-hint') }}
            </p>

            <!-- Erase: a contact of this workspace, for its admins. The
                 section asks the server and shows nothing for anyone else. -->
            <PersonErasureSection
              v-if="isManagingOtherUser && authStore.isAdmin && targetUser"
              :uuid="targetUser.uuid"
              :name="targetUser.name"
              @erased="router.push({ path: '/users', query: { population: 'requesters' } })"
            />
          </div>
          </template>
        </div>
      </div>
    </div>

    <!-- Delete Confirmation Modal -->
    <Modal
      :show="showDeleteModal"
      :title="t('user-settings-delete-modal-title')"
      @close="cancelDelete"
    >
      <div class="flex flex-col gap-4">
        <div class="bg-status-error/20 border border-status-error/50 rounded-lg p-4">
          <div class="flex gap-3">
            <Icon name="warning" size="lg" class="text-status-error-ui flex-shrink-0" />
            <div class="flex flex-col gap-2">
              <p class="font-medium text-status-error">
                {{ t('user-settings-delete-modal-warning', { name: currentUser?.name ?? '' }) }}
              </p>
              <p class="text-sm text-status-error">{{ t('user-settings-delete-modal-removes') }}</p>
              <ul class="list-disc list-inside text-sm text-status-error flex flex-col gap-1">
                <li>{{ t('user-settings-delete-item-profile') }}</li>
                <li>{{ t('user-settings-delete-item-tickets') }}</li>
                <li>{{ t('user-settings-delete-item-comments') }}</li>
                <li>{{ t('user-settings-delete-item-access') }}</li>
              </ul>
            </div>
          </div>
        </div>

        <ConfirmIdentity
          ref="deleteIdentity"
          v-model:ready="deleteIdentityReady"
          @submit="deleteAccount"
        />
        <p v-if="deleteError" class="text-sm text-status-error">{{ deleteError }}</p>

        <div class="flex justify-end gap-3 pt-2">
          <Button variant="secondary" :disabled="isDeleting" @click="cancelDelete">
            {{ t('user-settings-delete-cancel') }}
          </Button>
          <Button
            variant="danger"
            :loading="isDeleting"
            :disabled="deleteConfirmDisabled"
            @click="deleteAccount"
          >
            {{ t('user-settings-delete-confirm') }}
          </Button>
        </div>
      </div>
    </Modal>
  </div>
</template>

<style scoped>
/* Smooth transitions for theme selection */
.theme-option {
  transition: all 0.2s ease-in-out;
}

.theme-option:hover {
  transform: translateY(-1px);
}
</style> 