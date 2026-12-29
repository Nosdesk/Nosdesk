import { createRouter, createWebHistory, type RouteLocationNormalized } from 'vue-router'
import { withWorkspaceRouting, installWorkspaceGuard, installSlugCarrier, workspaceSlugOf } from './workspaceRouting'
import { installNavigationTracking } from './navigation'
import { canOpenRoute, isGatedRoute, routeViewer } from './access'
import { fetchInstanceConfig, getWorkspaceRouting } from '@nosdesk/core/services/instanceConfig'
import { activeWorkspaceSlug, lastWorkspaceSlug, setActiveWorkspaceSlug } from '@/services/activeWorkspace'
import { transport } from '@nosdesk/core/transport'
import { ticketNumberForId } from '@/utils/ticketNumbers'
import LoginView from '../views/LoginView.vue'
import PasswordResetView from '../views/PasswordResetView.vue'
import OnboardingView from '../views/OnboardingView.vue'
import ErrorView from '../views/ErrorView.vue'
import { legacyPdfViewerRedirect } from '@/utils/pdfSource'
import authService from '@nosdesk/core/services/authService'
import { preloadDocumentationPage } from './documentationPreload'
import { canonicalTicketListEntry, DEFAULT_TICKET_VIEW, TICKET_LIST_PATH, ticketListQuery } from '@/utils/ticketListLink'
// The app's views load with their route, so a signed-out visitor's first
// screen (sign-in, set-up, an error) doesn't wait for the editor, the
// sync views and everything they import. The sidebar's links prefetch
// their sections (v-prefetch), and warmAppViews loads the rest once
// someone is signed in.
const DashboardView = () => import('../views/DashboardView.vue')
const TicketView = () => import('../views/TicketView.vue')
const TicketsListView = () => import('@/sync/views/TicketsListView.vue')
const ProjectsView = () => import('../views/ProjectsView.vue')
const ProjectDetailView = () => import('../views/ProjectDetailView.vue')
const CycleDetailView = () => import('../views/CycleDetailView.vue')
const ProjectCyclesView = () => import('../views/ProjectCyclesView.vue')
const UserProfileView = () => import('../views/UserProfileView.vue')
const DocumentationIndexView = () => import('@/views/DocumentationIndexView.vue')
const DocumentView = () => import('@/views/DocumentView.vue')
const ProfileSettingsView = () => import('@/views/ProfileSettingsView.vue')

/** The personal Settings pages, each at `/settings/<section>`. */
const PERSONAL_SETTINGS_SECTIONS = ['profile', 'appearance', 'language', 'notifications', 'security']

/**
 * Load the views a signed-in person opens from inside other views (a ticket
 * from the list, a page from the docs), which the sidebar can't prefetch.
 * Fire and forget: a failure surfaces on the real navigation.
 */
export function warmAppViews(): void {
  for (const view of [TicketView, DocumentView]) void view().catch(() => {})
}

declare module 'vue-router' {
  interface RouteMeta {
    /// Optional because children of an authenticated parent inherit
    /// `requiresAuth` via `to.matched.some(...)`. Set explicitly only
    /// to override the inherited value (e.g. a public child of a
    /// protected layout).
    requiresAuth?: boolean;
    title?: string;
    titleKey?: string;
    titleKeyArgs?: Record<string, string | number>;
    layout?: string;
    adminRequired?: boolean;
    /** Gate to owners/admins of the CURRENT workspace (tenant self-serve),
     * as opposed to `adminRequired` which also admits platform admins.
     * Used by the workspace member-management page. */
    workspaceAdminRequired?: boolean;
    /** Gate to platform admins only (Nosdesk operators). Operator/instance
     * surfaces a workspace admin must never reach even in the /admin console:
     * cross-tenant workspace lifecycle, backups, search index, auth providers.
     * Further restricts an `adminRequired` subtree (see ./access). */
    platformAdminRequired?: boolean;
    /** Gate to staff (agents and admins). A requester signed in to the
     * agent app is sent home, as the API would refuse them anyway. */
    staffRequired?: boolean;
    /** Within an adminRequired subtree, also allow the standalone
     * audit_reviewer role to reach this route (Item C/D4). */
    auditReviewerAllowed?: boolean;
    createButtonText?: string;
    createButtonTextKey?: string;
    createButtonIcon?: 'plus' | 'ticket' | 'user' | 'device' | 'project' | 'document';
    preloadedDocument?: unknown;
    /** Hierarchical parent for back navigation when there is no in-app history
     * (deep link / cold start): a slug-free path, or a function of the route for
     * dynamic parents. See `resolveBackTarget` in ./navigation. */
    parent?: string | ((route: RouteLocationNormalized) => string);
  }
}

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  // Restore window scroll on back/forward (savedPosition is only set on
  // popstate), else start new views at the top — part of a well-designed back.
  // List views scroll inside an overflow:auto container and manage their own
  // restoration in useListPage (keyed by fullPath), so this governs only
  // window-scrolling views and never fights that container logic.
  scrollBehavior(_to, _from, savedPosition) {
    return savedPosition ?? { top: 0 }
  },
  routes: withWorkspaceRouting([
    {
      path: '/login',
      name: 'login',
      component: LoginView,
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-login'
      }
    },
    {
      path: '/reset-password',
      name: 'reset-password',
      component: PasswordResetView,
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-reset-password'
      }
    },
    {
      // Opened from a mail client, so it must render without a session.
      path: '/verify-email',
      name: 'verify-email',
      component: () => import('@/views/VerifyEmailView.vue'),
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-verify-email'
      }
    },
    {
      path: '/mfa-setup',
      name: 'mfa-setup',
      component: () => import('@/views/MFASetupView.vue'),
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-mfa-setup'
      }
    },
    {
      path: '/accept-invitation',
      name: 'accept-invitation',
      component: () => import('@/views/AcceptInvitationView.vue'),
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-accept-invitation'
      }
    },
    {
      path: '/onboarding',
      name: 'onboarding',
      component: OnboardingView,
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-onboarding'
      }
    },
    {
      path: '/no-workspace-access',
      name: 'no-workspace-access',
      component: () => import('@/views/NoWorkspaceAccessView.vue'),
      // requiresAuth:false keeps this route bare (no `/:workspace?` prefix) so
      // the post-login landing guard, which only fires on requiresAuth routes,
      // never re-redirects here and loops. The user is authenticated; they just
      // have no workspace to land on.
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-no-workspace-access',
      },
    },
    {
      // A requester signed in to the native app (self-hosted): their requests
      // are in the portal, which opens in the browser.
      path: '/requests',
      name: 'requester-portal',
      component: () => import('@/views/RequesterPortalView.vue'),
      meta: { layout: 'blank', requiresAuth: false, titleKey: 'route-title-requester-portal' },
    },
    {
      path: '/submit-ticket',
      name: 'guest-submit-ticket',
      component: () => import('@/views/public/GuestTicketSubmitView.vue'),
      meta: { layout: 'blank', requiresAuth: false, titleKey: 'route-title-guest-submit-ticket' }
    },
    {
      path: '/docs',
      name: 'public-docs-list',
      component: () => import('@/views/public/PublicDocsView.vue'),
      meta: { layout: 'blank', requiresAuth: false, titleKey: 'route-title-documentation' }
    },
    {
      path: '/docs/:slug',
      name: 'public-doc',
      component: () => import('@/views/public/PublicDocView.vue'),
      props: true,
      meta: { layout: 'blank', requiresAuth: false, titleKey: 'route-title-documentation' }
    },
    {
      path: '/help',
      name: 'public-help',
      component: () => import('@/views/public/HelpView.vue'),
      meta: { layout: 'blank', requiresAuth: false, titleKey: 'route-title-help' }
    },
    {
      // The setup flow: a new staff member's essentials, once, on first
      // sign-in; any single step again from Finish setting up.
      path: '/welcome/:step?',
      name: 'setup-flow',
      component: () => import('@/views/SetupFlowView.vue'),
      meta: { layout: 'blank', requiresAuth: true, titleKey: 'route-title-setup-flow' },
    },
    {
      path: '/',
      name: 'home',
      component: DashboardView,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-dashboard',
        createButtonTextKey: 'header-create-ticket',
        createButtonIcon: 'ticket',
      }
    },
    {
      // Help, problem reports, feature requests and Your requests. Its own
      // path: `/help` is the guest help centre. The answer mail links one
      // request, `requests/:id`, which signs a signed-out reader in first.
      path: '/help-and-feedback',
      name: 'help',
      component: () => import('@/views/HelpAndFeedbackView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-help',
      }
    },
    {
      path: '/help-and-feedback/requests/:id',
      name: 'help-request',
      component: () => import('@/views/HelpAndFeedbackView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-help',
      }
    },
    {
      path: '/inbox',
      name: 'inbox',
      component: () => import('@/views/NotificationInboxView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-inbox',
      }
    },
    {
      path: '/tickets',
      name: 'tickets',
      component: TicketsListView,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-tickets',
        createButtonTextKey: 'header-create-ticket',
        createButtonIcon: 'ticket',
      }
    },
    {
      // Full-page plugin surface for a `nav.item` contribution (see
      // plugins/pluginPage.ts). The view resolves the plugin + component from
      // the params and renders it in a sandbox frame.
      path: '/plugins/:uuid/pages/:component',
      name: 'plugin-page',
      component: () => import('@/views/PluginPageView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-plugin-page',
      }
    },
    {
      // The ticket's number within the workspace (an older server's id; see
      // utils/ticketNumbers). TicketView resolves it to the id.
      path: '/tickets/:number(\\d+)',
      name: 'ticket-view',
      component: TicketView,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-ticket-view',
        parent: '/tickets',
        createButtonTextKey: 'header-create-ticket',
        createButtonIcon: 'ticket',
        // No REST prefetch: TicketView is pool-native and bootstraps
        // the ticket's sync group (`ticket:<id>`) on entry, reading
        // everything from the object pool.
      },
      beforeEnter: (to) => {
        to.meta.key = to.params.number
      }
    },
    {
      // A ticket known only by id (an older notification, a stored link):
      // look its number up and land on its route. Never renders.
      path: '/tickets/id/:id(\\d+)',
      name: 'ticket-by-id',
      component: TicketView,
      meta: { requiresAuth: true },
      beforeEnter: async (to) => {
        const number = await ticketNumberForId(Number(to.params.id))
        if (number === undefined) return { path: TICKET_LIST_PATH, query: ticketListQuery({ view: DEFAULT_TICKET_VIEW }), replace: true }
        return {
          name: 'ticket-view',
          params: { ...to.params, id: undefined, number: String(number) },
          query: to.query,
          hash: to.hash,
          replace: true,
        }
      },
    },
    {
      path: '/users/:uuid',
      name: 'user-profile',
      component: UserProfileView,
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-user-profile',
        parent: '/users'
      },
      beforeEnter: (to) => {
        // Set a generic title initially, the component will update it after fetching the user
        to.meta.titleKey = 'route-title-user-profile'
      }
    },
    {
      path: '/users/:uuid/settings/:section?',
      name: 'user-settings',
      component: ProfileSettingsView,
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-user-settings',
        adminRequired: true
      },
      beforeEnter: async (to) => {
        // Update title based on section
        const section = to.params.section as string;
        // Notification preferences are the person's own, so someone else's
        // settings never offer them; open their Profile instead.
        if (section === 'notifications') {
          const { useAuthStore } = await import('@/stores/auth');
          if (to.params.uuid !== useAuthStore().user?.uuid) {
            return {
              name: 'user-settings',
              params: { ...to.params, section: undefined },
              query: to.query,
              hash: to.hash,
              replace: true,
            };
          }
        }
        const sectionTitleKeys: Record<string, string> = {
          profile: 'route-title-user-settings-profile',
          appearance: 'route-title-user-settings-appearance',
          language: 'route-title-user-settings-language',
          notifications: 'route-title-user-settings-notifications',
          security: 'route-title-user-settings-security'
        };

        if (section && sectionTitleKeys[section]) {
          to.meta.titleKey = sectionTitleKeys[section];
        } else {
          // No section param means base settings URL = profile section
          to.meta.titleKey = 'route-title-user-settings-profile';
        }
      }
    },
    {
      path: '/projects',
      name: 'projects',
      component: ProjectsView,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-projects',
        createButtonTextKey: 'header-create-project',
        createButtonIcon: 'project',
      }
    },
    {
      // Cycles are reached through their project (the per-project
      // Cycles tab), not a workspace-wide rollup. This shareable
      // detail route stays so a cycle's URL is bookmarkable.
      path: '/cycles/:uuid',
      name: 'cycle-detail',
      component: CycleDetailView,
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-cycle-detail',
      }
    },
    {
      path: '/projects/:id/gantt',
      name: 'project-gantt',
      component: () => import('../views/ProjectGanttView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-project-gantt',
      }
    },
    {
      path: '/projects/:id/cycles',
      name: 'project-cycles',
      component: ProjectCyclesView,
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-cycles',
      }
    },
    {
      // Make/model catalog. Agent-accessible (operational reference data),
      // a sibling of the inventory view.
      path: '/assets/catalog',
      name: 'asset-catalog',
      component: () => import('../views/AssetCatalogView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-asset-catalog',
      }
    },
    {
      // Native asset groups. Agent-accessible operational reference data,
      // a sibling of the inventory + catalog views.
      path: '/assets/groups',
      name: 'asset-groups',
      component: () => import('../views/AssetGroupsView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-asset-groups',
      }
    },
    {
      // Records of work across every asset, a sibling of the inventory,
      // catalog and groups views. Staff only, as records are.
      path: '/assets/records',
      name: 'asset-records',
      component: () => import('../views/AssetRecordsView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-asset-records',
      }
    },
    {
      path: '/projects/:id',
      name: 'project-detail',
      component: ProjectDetailView,
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-project-detail',
        parent: '/projects',
        createButtonTextKey: 'header-add-ticket',
        createButtonIcon: 'ticket',
      },
      beforeEnter: (to) => {
        to.meta.key = to.params.id
      }
    },
    {
      path: '/error/:code?/:message?',
      name: 'error',
      component: ErrorView,
      props: true,
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-error'
      }
    },
    {
      path: '/users',
      name: 'users',
      component: () => import('../views/UsersListView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-users',
        createButtonTextKey: 'header-create-user',
        createButtonIcon: 'user',
      }
    },
    {
      path: '/workspace/members',
      name: 'workspace-members',
      component: () => import('../views/workspace/WorkspaceMembersView.vue'),
      meta: {
        requiresAuth: true,
        workspaceAdminRequired: true,
        titleKey: 'route-title-workspace-members',
        createButtonTextKey: 'workspace-members-invite',
        createButtonIcon: 'user',
      }
    },
    // Assets (formerly /devices). The list / create / detail
    // views are the same components rebranded; `/devices*` paths
    // resolve to a redirect below so existing deep links and
    // bookmarks keep working.
    {
      path: '/assets',
      name: 'assets',
      component: () => import('../views/AssetsListView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-assets',
        createButtonTextKey: 'header-create-asset',
        createButtonIcon: 'device',
      }
    },
    {
      path: '/assets/:id',
      name: 'asset-view',
      component: () => import('../views/AssetView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-asset-view',
        parent: '/assets'
      }
    },
    // Places: the tree of sites beside the map, and a site's page. Staff
    // only: a requester sees no place (`access.ts`, and the API refuses).
    // One record serves a site and a location inside it, so narrowing to a
    // location keeps the page mounted.
    {
      path: '/places',
      name: 'places',
      component: () => import('../views/PlacesView.vue'),
      meta: {
        requiresAuth: true,
        staffRequired: true,
        titleKey: 'route-title-places',
        createButtonTextKey: 'places-add',
        createButtonIcon: 'plus',
      }
    },
    // Who made the map: OpenStreetMap's licence, the tiles and every address
    // pack's notice. Every map's credit links here. Staff only, as maps are:
    // the portal draws none.
    {
      path: '/places/credits',
      name: 'place-credits',
      component: () => import('../views/PlaceCreditsView.vue'),
      meta: {
        requiresAuth: true,
        staffRequired: true,
        titleKey: 'route-title-place-credits',
        parent: '/places'
      }
    },
    {
      path: '/places/:id(\\d+)/:locationId(\\d+)?',
      name: 'place-view',
      component: () => import('../views/PlaceView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        staffRequired: true,
        titleKey: 'route-title-place-view',
        parent: '/places'
      }
    },
    // Clients: the organisations the workspace serves, and a client's
    // page (location 1.2, P15). Staff only, as Places: a requester's own
    // client is never a page of theirs, and the API answers them with
    // name and code alone.
    {
      path: '/clients',
      name: 'clients',
      component: () => import('../views/ClientsView.vue'),
      meta: {
        requiresAuth: true,
        staffRequired: true,
        titleKey: 'route-title-clients',
        createButtonTextKey: 'clients-add',
        createButtonIcon: 'plus',
      }
    },
    {
      path: '/clients/:id(\\d+)',
      name: 'client-view',
      component: () => import('../views/ClientView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        staffRequired: true,
        titleKey: 'route-title-client-view',
        parent: '/clients'
      }
    },
    // Legacy redirects. Anyone landing on the old /devices paths
    // (bookmarks, external integrations, in-app links we haven't
    // migrated yet) bounces to the new /assets equivalent so the
    // rename is transparent.
    { path: '/devices', redirect: '/assets' },
    { path: '/devices/new', redirect: '/assets' },
    {
      path: '/devices/:id',
      redirect: (to) => ({ path: `/assets/${to.params.id}` }),
    },
    {
      path: '/documentation',
      name: 'documentation',
      component: DocumentationIndexView,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-documentation',
        createButtonTextKey: 'header-create-document',
        createButtonIcon: 'document',
      }
    },
    {
      path: '/documentation/drafts',
      name: 'documentation-drafts',
      component: () => import('../views/DocumentationDraftsView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-documentation-drafts'
      }
    },
    {
      path: '/documentation/collections/:slug',
      name: 'collection-view',
      component: () => import('../views/CollectionView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-collection'
      }
    },
    {
      path: '/documentation/archived',
      name: 'documentation-archived',
      component: () => import('../views/DocumentationArchivedView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-documentation-archived'
      }
    },
    {
      path: '/documentation/trash',
      name: 'documentation-trash',
      component: () => import('../views/DocumentationTrashView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-documentation-trash'
      }
    },
    {
      path: '/documentation/gaps',
      name: 'documentation-gaps',
      component: () => import('../views/DocumentationGapsView.vue'),
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-knowledge-gaps'
      }
    },
    {
      path: '/documentation/gaps/:id',
      name: 'documentation-gap-detail',
      component: () => import('../views/DocumentationGapsView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-knowledge-gaps'
      }
    },
    {
      path: '/documentation/:path',
      name: 'documentation-page',
      component: DocumentView,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-documentation'
      },
      props: true,
      beforeEnter: preloadDocumentationPage
    },
    {
      path: '/profile',
      name: 'profile-redirect',
      component: () => null, // Empty component since this route redirects
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-profile'
      },
      beforeEnter: async (to, from, next) => {
        // Import auth store to get current user
        const { useAuthStore } = await import('@/stores/auth');
        const authStore = useAuthStore();
        
        // If user is authenticated and has a UUID, redirect to their profile
        if (authStore.user?.uuid) {
          next(`/users/${authStore.user.uuid}`);
        } else {
          // Fallback to profile settings if no user UUID is available
          next('/settings/profile');
        }
      }
    },
    {
      // One Settings: the person's own settings ("You") and, for admins, the
      // workspace's, in one sidebar (AdminLayout). The workspace pages keep
      // their /admin/* addresses; the home and the personal pages live here.
      path: '/settings',
      component: () => import('../views/AdminLayout.vue'),
      meta: { requiresAuth: true },
      children: [
        {
          path: '',
          name: 'settings-home',
          component: () => import('../views/SettingsHomeView.vue'),
          meta: { titleKey: 'route-title-profile-settings' }
        },
        {
          path: `:section(${PERSONAL_SETTINGS_SECTIONS.join('|')})`,
          name: 'settings-section',
          component: ProfileSettingsView,
          // Titled per section in the beforeResolve below: moving between
          // sections reuses this record, so beforeEnter would not run.
          meta: { titleKey: 'route-title-profile-settings' }
        },
      ]
    },
    {
      // Earlier address of the personal pages, kept for links and bookmarks.
      path: '/profile/settings/:section?',
      name: 'profile-settings',
      redirect: (to) => ({
        name: 'settings-section',
        params: {
          ...to.params,
          section: PERSONAL_SETTINGS_SECTIONS.includes(to.params.section as string)
            ? (to.params.section as string)
            : 'profile'
        },
        query: to.query,
        hash: to.hash
      })
    },
    {
      path: '/admin',
      component: () => import('../views/AdminLayout.vue'),
      meta: {
        requiresAuth: true,
        adminRequired: true
      },
      children: [
        {
          // The Administration home is the Settings home now.
          path: '',
          name: 'admin-index',
          redirect: (to) => ({ name: 'settings-home', params: to.params, query: to.query, hash: to.hash })
        },
        { path: 'settings', redirect: '/admin' },
        {
          path: 'setup',
          name: 'admin-setup',
          component: () => import('../views/admin/SetupView.vue'),
          meta: { titleKey: 'route-title-admin-setup' }
        },
        {
          path: 'regional',
          name: 'admin-regional',
          component: () => import('../views/admin/RegionalSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-regional' }
        },
        {
          path: 'groups',
          name: 'admin-groups',
          component: () => import('../views/GroupsManagementView.vue'),
          meta: { titleKey: 'route-title-admin-groups' }
        },
        {
          path: 'groups/:uuid/configure',
          name: 'group-configuration',
          component: () => import('../views/GroupConfigurationView.vue'),
          props: true,
          meta: { titleKey: 'route-title-group-configuration' }
        },
        {
          path: 'categories',
          name: 'admin-categories',
          component: () => import('../views/CategoriesManagementView.vue'),
          meta: { titleKey: 'route-title-admin-categories' }
        },
        {
          path: 'user-fields',
          name: 'admin-user-fields',
          component: () => import('../views/admin/UserFieldsView.vue'),
          meta: { titleKey: 'route-title-admin-user-fields' }
        },
        // Assignment rules became rules in 1.2.
        { path: 'assignment-rules', redirect: '/admin/rules' },
        {
          path: 'workflow',
          name: 'admin-workflow',
          component: () => import('../views/admin/WorkflowStatesView.vue'),
          meta: { titleKey: 'route-title-admin-workflow' }
        },
        {
          path: 'asset-kinds',
          name: 'admin-asset-kinds',
          component: () => import('../views/admin/AssetKindsView.vue'),
          meta: { titleKey: 'route-title-admin-asset-kinds' }
        },
        {
          path: 'asset-kinds/new',
          name: 'admin-asset-kinds-new',
          component: () => import('../views/admin/AssetKindEditView.vue'),
          meta: { titleKey: 'route-title-admin-asset-kinds-new' }
        },
        {
          path: 'asset-kinds/:id(\\d+)',
          name: 'admin-asset-kinds-edit',
          component: () => import('../views/admin/AssetKindEditView.vue'),
          meta: { titleKey: 'route-title-admin-asset-kinds-edit' }
        },
        {
          path: 'asset-record-types',
          name: 'admin-asset-record-types',
          component: () => import('../views/admin/AssetRecordTypesView.vue'),
          meta: { titleKey: 'route-title-admin-asset-record-types' }
        },
        {
          path: 'asset-record-types/new',
          name: 'admin-asset-record-types-new',
          component: () => import('../views/admin/AssetRecordTypeEditView.vue'),
          meta: { titleKey: 'route-title-admin-asset-record-types-new' }
        },
        {
          path: 'asset-record-types/:id(\\d+)',
          name: 'admin-asset-record-types-edit',
          component: () => import('../views/admin/AssetRecordTypeEditView.vue'),
          meta: { titleKey: 'route-title-admin-asset-record-types-edit' }
        },
        {
          path: 'api-tokens',
          name: 'admin-api-tokens',
          component: () => import('../views/ApiTokensView.vue'),
          meta: { titleKey: 'route-title-admin-api-tokens' }
        },
        // Workspaces lifecycle + member management (Phase 4 W1/W3).
        // Both views are scaffolded stubs — data layer wired, template
        // ready for Cursor to flesh out the UI.
        {
          path: 'workspaces',
          name: 'admin-workspaces',
          component: () => import('../views/admin/AdminWorkspacesView.vue'),
          meta: { titleKey: 'route-title-admin-workspaces', platformAdminRequired: true }
        },
        {
          path: 'license',
          name: 'admin-license',
          component: () => import('../views/admin/LicenseCloudView.vue'),
          meta: { titleKey: 'route-title-admin-license', platformAdminRequired: true }
        },
        {
          path: 'workspaces/:id(\\d+)/members',
          name: 'admin-workspace-members',
          component: () => import('../views/admin/AdminWorkspaceMembersView.vue'),
          props: true,
          meta: { titleKey: 'route-title-admin-workspace-members', platformAdminRequired: true }
        },
        {
          path: 'saved-replies',
          name: 'admin-canned-responses',
          component: () => import('../views/CannedResponsesView.vue'),
          meta: { titleKey: 'route-title-admin-canned-responses' }
        },
        {
          path: 'saved-replies/new',
          name: 'admin-canned-responses-new',
          component: () => import('../views/CannedResponseEditView.vue'),
          meta: { titleKey: 'route-title-admin-canned-responses-new' }
        },
        {
          path: 'saved-replies/:id(\\d+)',
          name: 'admin-canned-responses-edit',
          component: () => import('../views/CannedResponseEditView.vue'),
          meta: { titleKey: 'route-title-admin-canned-responses-edit' }
        },
        // The feature was "canned responses"; old links keep working.
        { path: 'canned-responses', redirect: { name: 'admin-canned-responses' } },
        { path: 'canned-responses/new', redirect: { name: 'admin-canned-responses-new' } },
        {
          path: 'canned-responses/:id(\\d+)',
          redirect: (to) => ({ name: 'admin-canned-responses-edit', params: { id: to.params.id } })
        },
        {
          path: 'rules',
          name: 'admin-rules',
          component: () => import('../views/SettingsRulesView.vue'),
          meta: { titleKey: 'route-title-admin-rules' }
        },
        {
          path: 'rules/activity',
          name: 'admin-rules-activity',
          component: () => import('../views/RuleActivityView.vue'),
          meta: { titleKey: 'route-title-admin-rules-activity' }
        },
        {
          path: 'rules/conflicts',
          name: 'admin-rules-conflicts',
          component: () => import('../views/RuleConflictsView.vue'),
          meta: { titleKey: 'route-title-admin-rules-conflicts' }
        },
        {
          path: 'rules/new',
          name: 'admin-rules-new',
          component: () => import('../views/RuleEditView.vue'),
          meta: { titleKey: 'route-title-admin-rules-new' }
        },
        {
          path: 'rules/:id(\\d+)',
          name: 'admin-rules-edit',
          component: () => import('../views/RuleEditView.vue'),
          meta: { titleKey: 'route-title-admin-rules-edit' }
        },
        {
          path: 'webhooks',
          name: 'admin-webhooks',
          component: () => import('../views/WebhooksView.vue'),
          meta: { titleKey: 'route-title-admin-webhooks' }
        },
        {
          // Was previously a top-level `/admin/sla` route, which
          // unmounted AdminLayout (and its sidebar) on every visit
          // and silently bypassed the admin gate (the standalone
          // route used `requiresAdmin` instead of `adminRequired`,
          // so the nav guard never triggered). Nesting under
          // `/admin` inherits both the layout shell and the
          // parent's `adminRequired: true` meta.
          path: 'sla',
          name: 'admin-sla',
          component: () => import('../views/SlaAdminView.vue'),
          meta: { titleKey: 'route-title-admin-sla' }
        },
        {
          path: 'plugins',
          name: 'admin-plugins',
          component: () => import('../views/admin/plugins/PluginListView.vue'),
          meta: { titleKey: 'route-title-admin-plugins' }
        },
        {
          path: 'plugins/registry',
          name: 'admin-plugin-registry',
          component: () => import('../views/PluginRegistryView.vue'),
          meta: { titleKey: 'route-title-admin-plugin-registry' }
        },
        {
          path: 'plugins/install',
          name: 'admin-plugin-sideload',
          component: () => import('../views/admin/plugins/PluginSideloadView.vue'),
          meta: { titleKey: 'route-title-admin-plugin-sideload' }
        },
        {
          path: 'plugins/:uuid',
          name: 'admin-plugin-detail',
          component: () => import('../views/admin/plugins/PluginDetailView.vue'),
          meta: { titleKey: 'route-title-admin-plugin-detail' }
        },
        {
          path: 'auth-providers',
          name: 'admin-auth-providers',
          component: () => import('../views/AuthProvidersView.vue'),
          meta: { titleKey: 'route-title-admin-auth-providers', platformAdminRequired: true }
        },
        {
          path: 'search',
          name: 'admin-search',
          component: () => import('../views/SearchManagementView.vue'),
          meta: { titleKey: 'route-title-admin-search', platformAdminRequired: true }
        },
        {
          path: 'system-settings',
          name: 'admin-system-settings',
          component: () => import('../views/SystemSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-system-settings' }
        },
        {
          path: 'settings/branding',
          name: 'admin-branding',
          component: () => import('../views/BrandingSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-branding' }
        },
        {
          path: 'notification-defaults',
          name: 'admin-notification-defaults',
          component: () => import('../views/admin/NotificationDefaultsView.vue'),
          meta: { titleKey: 'route-title-admin-notification-defaults' }
        },
        {
          // Item C/W5: unified audit feed. Workspace owners and admins
          // read their workspace's app events and changes; platform admins
          // and the standalone audit_reviewer role also see the
          // instance-wide sign-in events.
          path: 'audit',
          name: 'admin-audit',
          component: () => import('../views/admin/AdminAuditView.vue'),
          meta: { titleKey: 'route-title-admin-audit-log', auditReviewerAllowed: true }
        },
        {
          // The old tier-3-only view is superseded by the unified feed.
          path: 'audit-log',
          redirect: { name: 'admin-audit' }
        },
        {
          // Consolidated outbound-email admin: Setup + Activity sub-tabs.
          path: 'email',
          name: 'admin-email-delivery',
          component: () => import('../views/EmailDeliveryView.vue'),
          meta: { titleKey: 'route-title-admin-email-delivery', requiresAuth: true, adminRequired: true }
        },
        // The standalone outbound-email routes now live as sub-sections of
        // Email delivery; redirect old links/bookmarks to the right tab.
        {
          path: 'email-queue',
          name: 'admin-email-queue',
          redirect: { name: 'admin-email-delivery', query: { tab: 'activity' } }
        },
        {
          path: 'email-suppressions',
          name: 'admin-email-suppressions',
          redirect: { name: 'admin-email-delivery', query: { tab: 'activity' } }
        },
        {
          path: 'erasures',
          name: 'admin-erasures',
          component: () => import('../views/ErasureSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-erasures', adminRequired: true }
        },
        {
          path: 'approvals',
          name: 'admin-approvals',
          component: () => import('../views/ApprovalSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-approvals', adminRequired: true }
        },
        {
          path: 'widget',
          name: 'admin-widget',
          component: () => import('../views/WidgetSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-widget', adminRequired: true }
        },
        {
          path: 'teams',
          name: 'admin-teams',
          component: () => import('../views/TeamsSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-teams', adminRequired: true }
        },
        {
          path: 'requester-sign-in',
          name: 'admin-requester-sign-in',
          component: () => import('../views/RequesterSignInView.vue'),
          meta: { titleKey: 'route-title-admin-requester-sign-in', adminRequired: true }
        },
        {
          path: 'notices',
          name: 'admin-notices',
          component: () => import('../views/NoticesView.vue'),
          meta: { titleKey: 'route-title-admin-notices' }
        },
        {
          path: 'guest-access',
          name: 'admin-guest-access',
          component: () => import('../views/GuestAccessSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-guest-access', requiresAuth: true, adminRequired: true }
        },
        {
          path: 'email-settings',
          name: 'admin-email-settings',
          redirect: { name: 'admin-email-delivery' }
        },
        {
          path: 'email/sending-domain',
          name: 'admin-email-sending-domain',
          redirect: { name: 'admin-email-delivery' }
        },
        {
          path: 'channels',
          name: 'admin-channels',
          component: () => import('../views/ChannelsView.vue'),
          meta: { titleKey: 'route-title-admin-channels', requiresAuth: true, adminRequired: true }
        },
        {
          path: 'channels/email',
          name: 'admin-channels-email',
          component: () => import('../views/ChannelsEmailSettingsView.vue'),
          meta: { titleKey: 'route-title-admin-channels-email', requiresAuth: true, adminRequired: true }
        },
        {
          path: 'channels/forwarding',
          name: 'admin-channels-forwarding',
          component: () => import('../views/ChannelsForwardingView.vue'),
          meta: { titleKey: 'route-title-admin-channels-forwarding', requiresAuth: true, adminRequired: true }
        },
        {
          path: 'inbound/unrouted',
          name: 'admin-inbound-unrouted',
          component: () => import('../views/InboundUnroutedView.vue'),
          meta: { titleKey: 'route-title-admin-unrouted-inbound', requiresAuth: true, adminRequired: true, platformAdminRequired: true }
        },
        {
          path: 'bug-reports',
          name: 'admin-bug-reports',
          component: () => import('../views/admin/BugReportsView.vue'),
          meta: { titleKey: 'route-title-admin-bug-reports', requiresAuth: true, adminRequired: true, platformAdminRequired: true }
        },
        {
          path: 'places',
          name: 'admin-places',
          component: () => import('../views/admin/PlacesAdminView.vue'),
          meta: { titleKey: 'route-title-admin-places' }
        },
        {
          path: 'data-import',
          name: 'admin-data-import',
          component: () => import('../views/DataImportView.vue'),
          meta: { titleKey: 'route-title-admin-data-import' }
        },
        {
          path: 'data-import/microsoft-graph',
          name: 'admin-microsoft-graph',
          component: () => import('../views/MicrosoftGraphView.vue'),
          meta: { titleKey: 'route-title-admin-microsoft-graph' }
        },
        {
          path: 'ldap',
          name: 'admin-ldap',
          component: () => import('../views/LdapIntegrationView.vue'),
          meta: { titleKey: 'route-title-admin-ldap' }
        },
        {
          path: 'data-import/csv',
          name: 'admin-csv-import',
          component: () => import('../views/CsvImportView.vue'),
          meta: { titleKey: 'route-title-admin-csv-import' }
        },
        {
          path: 'data-import/documentation',
          name: 'admin-docs-import',
          component: () => import('../views/DocsImportView.vue'),
          meta: { titleKey: 'route-title-admin-docs-import' }
        },
        {
          path: 'data-import/matches',
          name: 'admin-import-saved-matches',
          component: () => import('../views/SavedMatchesView.vue'),
          meta: { titleKey: 'route-title-admin-import-saved-matches' }
        },
        {
          // Owner only and self-hosted only; the view says so to anyone else.
          path: 'data-import/workspace',
          name: 'admin-workspace-import',
          component: () => import('../views/WorkspaceImportView.vue'),
          meta: { titleKey: 'route-title-admin-workspace-import' }
        },
        {
          path: 'data-import/workspace/:id',
          name: 'admin-workspace-import-detail',
          component: () => import('../views/WorkspaceImportDetailView.vue'),
          meta: { titleKey: 'route-title-admin-workspace-import-detail' }
        },
        {
          path: 'data-import/imports/:id',
          name: 'admin-import-detail',
          component: () => import('../views/ImportDetailView.vue'),
          meta: { titleKey: 'route-title-admin-import-detail' }
        },
        {
          path: 'backup-restore',
          name: 'admin-backup-restore',
          component: () => import('../views/BackupRestoreView.vue'),
          meta: { titleKey: 'route-title-admin-backup-restore', platformAdminRequired: true }
        },
        {
          // An /admin URL that isn't a page. It sits inside the admin record so
          // the admin gate sees it first: a non-admin goes back to the
          // dashboard as from any admin page, and only an admin gets the 404.
          path: ':pathMatch(.*)*',
          name: 'admin-not-found',
          component: ErrorView,
          beforeEnter: () => ({ name: 'error', params: { code: '404' }, replace: true })
        }
      ]
    },
    {
      path: '/groups/:uuid',
      name: 'group-detail',
      component: () => import('../views/GroupDetailView.vue'),
      props: true,
      meta: {
        requiresAuth: true,
        titleKey: 'route-title-group-detail'
      }
    },
    {
      path: '/auth/microsoft/callback',
      name: 'microsoft-callback',
      component: () => import('../views/auth/OAuthCallbackView.vue'),
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-authenticating',
        oauthProvider: 'microsoft'
      }
    },
    {
      path: '/auth/oidc/callback',
      name: 'oidc-callback',
      component: () => import('../views/auth/OAuthCallbackView.vue'),
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-authenticating',
        oauthProvider: 'oidc'
      }
    },
    {
      // Where the "Confirm it's you" popup lands after the identity provider.
      // Reached by a cross-site redirect, so it must work without the session.
      path: '/auth/confirmed',
      name: 'auth-confirmed',
      component: () => import('../views/auth/AuthConfirmedView.vue'),
      meta: {
        layout: 'blank',
        requiresAuth: false,
        titleKey: 'route-title-auth-confirmed'
      }
    },
    {
      // Links from before PDFs opened over their ticket: open the same file
      // over its ticket (or the home page for an upload with no ticket).
      path: '/pdf-viewer',
      name: 'pdf-viewer',
      redirect: legacyPdfViewerRedirect,
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/error/404'
    }
  ]),
})

// Slug carrier: inject the active workspace slug into slug-less navigations up
// front, so they PUSH real history entries instead of being redirect-REPLACED by
// the guard below (which broke back/forward + native swipe-back). See
// ./workspaceRouting.
installSlugCarrier(router)

// Slug-in-path workspace guard (Model C). Registered first so it runs before
// the auth guards; inert for bare paths in host mode. See ./workspaceRouting.
installWorkspaceGuard(router)

// The tab title is set by useTitleManager (from usePageTitle claims and the
// route's titleKey), not here.

// ===== NAVIGATION GUARD MIDDLEWARE =====
// Modern Vue Router 4 pattern using return values instead of next() callbacks

/**
 * Check if system requires initial setup/onboarding
 * Redirects to onboarding if no admin user exists
 * Result is cached after first successful check to avoid API calls on every navigation
 */
let onboardingChecked = false;

async function checkOnboarding(to: RouteLocationNormalized, _from: RouteLocationNormalized) {
  // Skip check for error and login pages
  if (to.name === 'error' || to.name === 'login' || to.name === 'auth-confirmed') {
    return;
  }

  // Once setup is confirmed complete, no need to re-check
  if (onboardingChecked) {
    return;
  }

  try {
    const setupStatus = await authService.checkSetupStatus();

    if (setupStatus.requires_setup) {
      // No account exists yet, so nobody can be signed in: a session cookie
      // this browser still holds is from an earlier install. Forget it before
      // the guard below asks for the profile and the app starts on it.
      if (!setupStatus.assumed) {
        const { useAuthStore } = await import('@/stores/auth');
        await useAuthStore().forgetStaleSession();
      }
      return to.name === 'onboarding' ? undefined : { name: 'onboarding' };
    }

    // Setup is complete — cache the result
    onboardingChecked = true;
  } catch (error) {
    // The onboarding page asks for the status itself and reports a failure.
    if (to.name !== 'onboarding') console.error('Failed to check setup status:', error);
    // Continue navigation - error handled by onboarding component if needed
  }
}

/**
 * Pick the workspace to land an authenticated bare-route request on (path
 * mode). Prefer the device's last workspace when the user is still a member of
 * it, otherwise their first membership. Loads the membership list if it isn't
 * cached yet.
 */
async function defaultWorkspaceSlug(): Promise<string | null> {
  const { useMyWorkspacesStore } = await import('@/stores/myWorkspaces');
  const store = useMyWorkspacesStore();
  if (store.workspaces.length === 0) {
    try {
      await store.refetch();
    } catch {
      // fall through: nothing to land on, the caller passes through
    }
  }
  const slugs = store.workspaces.map((w) => w.slug);
  const last = lastWorkspaceSlug();
  if (last && slugs.includes(last)) return last;
  return store.workspaces[0]?.slug ?? null;
}

/**
 * Resolve where to land after a successful login, establishing the
 * workspace selection eagerly. Login paths call this instead of pushing a
 * bare `/`.
 *
 * Why login must own this: an in-app login (no full page reload — e.g. the
 * Tauri app signing back in after sign-out, which clears the active-workspace
 * slug) re-runs the guard's post-login landing against retained module state,
 * where it can leave the slug unset. Every request then omits the
 * `X-Nosdesk-Workspace` header and workspace-scoped calls fail closed
 * (`NoWorkspaceSelected`), which no in-session refresh recovers — only a cold
 * start does. Resolving + setting the slug here makes it deterministic.
 *
 * A `redirect` target from the login guard already carries its workspace slug
 * (path-mode fullPaths are slugged), so it is honoured as-is; only the bare-`/`
 * case needs the default workspace resolved. Host mode has no slug concept.
 */
export async function resolvePostLoginPath(redirect?: string | null): Promise<string> {
  if (redirect && redirect !== '/') return redirect;
  // Never decide on the pre-fetch 'host' default: a hosted (path-mode) instance
  // would then skip slug resolution and land on a bare '/' with no workspace.
  await fetchInstanceConfig();
  if (getWorkspaceRouting() !== 'path') return '/';
  const slug = await defaultWorkspaceSlug();
  if (!slug) return '/'; // no membership: the guard routes to no-workspace-access
  setActiveWorkspaceSlug(slug);
  return `/${slug}`;
}

/**
 * Navigate to the post-login landing. Every login surface calls this instead of
 * pushing a path itself, so the workspace is resolved once and the `?redirect=`
 * target is honoured uniformly. Pass an explicit target (e.g. OAuth's stored
 * path) to override the query, or `null` to ignore it.
 */
export async function landAfterLogin(redirect?: string | null): Promise<void> {
  const target =
    redirect === undefined
      ? router.currentRoute.value.query.redirect?.toString()
      : (redirect ?? undefined);
  await router.push(await resolvePostLoginPath(target));
}

/**
 * Turn the person away from a workspace the server refused (path mode): the URL
 * names one this account isn't in, or one that doesn't exist. That's a bad
 * link, not a lost session, so they stay signed in. Leave the workspace, which
 * stops the selection header naming it (every request under it is refused,
 * the workspace list included), load the profile outside any workspace, and
 * show the not-found page, whose way home lands in a workspace of theirs.
 */
async function leaveRefusedWorkspace(
  authStore: ReturnType<typeof import('@/stores/auth').useAuthStore>,
) {
  const { resetWorkspaceScopedState } = await import('@/stores/workspaceReset');
  await resetWorkspaceScopedState('switch');
  // Forced: the refused fetch started the failure cooldown, which would
  // otherwise skip this and leave the person with no profile.
  try {
    await authStore.fetchUserData({ force: true });
  } catch {
    // Handled below: with no profile there is nothing to stay signed in to.
  }
  if (!authStore.user) return { name: 'login' };
  return { name: 'error', params: { code: '404' }, replace: true };
}

/**
 * Fetch user data if authenticated but not yet loaded
 * Handles authentication state and redirects
 */
async function checkAuthentication(to: RouteLocationNormalized, _from: RouteLocationNormalized) {
  const { useAuthStore, isWorkspaceRefused } = await import('@/stores/auth');
  const authStore = useAuthStore();

  const requiresAuth = to.matched.some((record) => record.meta.requiresAuth);

  // The "Confirm it's you" popup reports back and closes: no session lookup,
  // and none of the app runtime (sync, SSE) a signed-in route starts.
  if (to.name === 'auth-confirmed') return;

  // Fetch user data if authenticated (cookie/user present) but user object not yet loaded
  if (authStore.isAuthenticated && !authStore.user && !authStore.loading && to.name !== 'login') {
    try {
      await authStore.fetchUserData();
    } catch (err) {
      if (isWorkspaceRefused(err)) return leaveRefusedWorkspace(authStore);
      // fetchUserData handles errors internally; the apiConfig interceptor
      // already handles 401 → refresh → retry. If it still fails, redirect.
      if (requiresAuth) {
        return { name: 'login', query: { redirect: to.fullPath } };
      }
    }
  }

  // Session restoration: when frontend auth state is cleared (e.g. page refresh after
  // the 15-min access token expires), attempt to restore the session using the 7-day
  // refresh token. fetchUserData() calls /auth/me → gets 401 → apiConfig interceptor
  // transparently refreshes the access token and retries the request. Only with a
  // session to restore: the CSRF cookie lives exactly as long as the refresh cookie,
  // so without it /auth/me and the refresh can only be refused.
  if (
    requiresAuth &&
    !authStore.isAuthenticated &&
    !authStore.loading &&
    to.name !== 'login' &&
    transport().auth.hasSession()
  ) {
    try {
      await authStore.fetchUserData();
    } catch (err) {
      if (isWorkspaceRefused(err)) return leaveRefusedWorkspace(authStore);
      // Refresh token expired or invalid — session cannot be restored
    }
    if (!authStore.user) {
      return { name: 'login', query: { redirect: to.fullPath } };
    }
    // Session restored. Deliberately do NOT return here: fall through to the
    // post-login landing branch below. A Tauri relaunch always restores its
    // session at the bare `tauri://localhost/` route (no slug in the URL), so
    // without falling through the workspace-selection header would never engage
    // and every tenant request would 404. On web the URL already carries the
    // slug, so this only affects the bare-route case. (fetchUserData set
    // user.value, so isAuthenticated is now true and the checks below pass.)
  }

  // Redirect unauthenticated users from protected routes
  if (requiresAuth && !authStore.isAuthenticated) {
    return { name: 'login', query: { redirect: to.fullPath } };
  }

  // Redirect authenticated users away from login/onboarding
  if (authStore.isAuthenticated && authStore.user) {
    if (to.path === '/login' || to.name === 'onboarding') {
      return { name: 'home' };
    }
  }

  // Post-login landing (path mode): an authenticated request to a bare
  // authenticated route carries no workspace in the URL (a fresh login, a
  // bookmark to `/`, a hard reload at the apex). Send it to a concrete
  // workspace so the slug routing, the selection header, and the per-workspace
  // cache all engage. Host mode never has a bare-vs-slugged distinction.
  if (
    getWorkspaceRouting() === 'path' &&
    requiresAuth &&
    authStore.isAuthenticated &&
    authStore.user &&
    !workspaceSlugOf(to)
  ) {
    const slug = await defaultWorkspaceSlug();
    if (slug) {
      const sub = to.fullPath === '/' ? '' : to.fullPath;
      return { path: `/${slug}${sub}` };
    }
    // Authenticated but member of no workspace: land on a clear "no access"
    // page rather than falling through to a workspace-required route that 404s.
    return { name: 'no-workspace-access' };
  }

  // Workspace-scoped identity. `workspace_role` is resolved per the pinned
  // workspace, so once a workspace is active (path mode, slug now in the URL),
  // resolve the user under it BEFORE the role-gated guard (checkRouteAccess,
  // registered after this one) and any workspace-scoped view renders. Awaiting here is the gate: login, refresh,
  // and switch all converge on one pinned /auth/me and the first paint already
  // carries the correct role. No-op in host mode and once already resolved.
  if (authStore.isAuthenticated && authStore.user) {
    try {
      await authStore.ensureWorkspaceIdentity();
    } catch (err) {
      if (isWorkspaceRefused(err)) return leaveRefusedWorkspace(authStore);
      throw err;
    }
  }

  // Load feature flags once per session for any authenticated route. Failures
  // are swallowed inside the store; the app falls back to flags-disabled.
  //
  // All of it belongs to a workspace. On the central app (path mode) a page
  // outside any workspace (the not-found page after a refused link, the "no
  // workspace" page) has none selected, so it loads nothing: every request
  // would be refused, and flags read there would be kept as the next
  // workspace's. Entering a workspace loads them.
  const outsideWorkspace = getWorkspaceRouting() === 'path' && !activeWorkspaceSlug();
  if (authStore.isAuthenticated && authStore.user && !outsideWorkspace) {
    const { useFeatureFlagsStore } = await import('@nosdesk/core/stores/featureFlags');
    const flagsStore = useFeatureFlagsStore();
    if (!flagsStore.loaded && !flagsStore.loading) {
      void flagsStore.load();
    }

    const { useWorkflowStatesStore } = await import('@nosdesk/core/stores/workflowStates');
    const wfStore = useWorkflowStatesStore();
    if (!wfStore.loaded && !wfStore.loading) {
      void wfStore.load();
    }

    // Hydrate the local-first sync runtime. hydrate() is idempotent
    // so re-entry to a protected route after the first call is a
    // no-op. Failure is non-fatal: the runtime degrades to memory-
    // only mode and the views still render — they just don't survive
    // a tab restart and lose live SSE updates.
    if (authStore.user?.uuid) {
      // One-time sync-runtime bootstrap (schema fetch + hydrate + SSE bridge),
      // single-flight inside the lifecycle. Instant after the first navigation
      // (returns the settled promise) and runs exactly once even under rapid
      // concurrent navigations — so it no longer adds a per-nav /sync/schema
      // round-trip nor races hydrate()'s IndexedDB open. The prefix guard ran
      // before this, so the workspace slug is already set for cache keying.
      const { ensureSyncRuntime } = await import('@/sync/lifecycle');
      await ensureSyncRuntime(authStore.user.uuid, activeWorkspaceSlug());
    }
  }
}

/**
 * Role-gated routes (admin, workspace admin, platform admin) send anyone who
 * may not open them back to the dashboard. The same check decides whether a
 * link to the route is offered at all; see ./access.
 */
async function checkRouteAccess(to: RouteLocationNormalized) {
  if (!isGatedRoute(to.matched)) return;
  const { useAuthStore } = await import('@/stores/auth');
  if (canOpenRoute(to.matched, routeViewer(useAuthStore()))) return;
  return { name: 'home' };
}

/**
 * A new staff member's first landing opens the setup flow instead of Home,
 * once per part (`components/setupFlow/setupFlowState.ts`). Only Home is redirected:
 * a link into a ticket or anywhere else is honoured as it is.
 */
async function offerSetupFlow(to: RouteLocationNormalized) {
  if (to.name !== 'home') return
  const { useAuthStore } = await import('@/stores/auth')
  const authStore = useAuthStore()
  const user = authStore.user
  if (!user) return
  const { carryOverLegacySetupFlowMark, shouldOfferSetupFlow, workspacePartOffered } = await import(
    '@/components/setupFlow/setupFlowState'
  )
  carryOverLegacySetupFlowMark(user)
  // Their own part, once per account; or, for an admin who has done theirs,
  // the workspace's part alone while nobody has walked it.
  const offered =
    shouldOfferSetupFlow(user) ||
    (authStore.isAdmin && (await workspacePartOffered(activeWorkspaceSlug())))
  if (!offered) return
  return { name: 'setup-flow', params: { ...to.params } }
}

// Register middleware in order of execution
// Each personal Settings page has its own title.
router.beforeResolve((to) => {
  if (to.name === 'settings-section') {
    to.meta.titleKey = `route-title-profile-settings-${to.params.section as string}`
  }
})

router.beforeEach(checkOnboarding);
router.beforeEach(checkAuthentication);
router.beforeEach(checkRouteAccess);
router.beforeEach(offerSetupFlow);
// A bare /tickets opens the default view, in place when the list already shows.
router.beforeEach(canonicalTicketListEntry);

// Diagnostic breadcrumb on every successful navigation. Uses
// `to.path` (no query/fragment) and scrubUrl masks UUID segments
// inside the breadcrumbs helper, so reset tokens and OAuth fragments
// never enter the ring.
import { pushRoute as pushRouteBreadcrumb } from '@/services/diagnostics/breadcrumbs'
import { isStaleChunkError, reloadForNewBuild } from '@/utils/staleBuild'
router.afterEach((to) => {
  pushRouteBreadcrumb(to.path)
})

// Track in-app navigation depth so back affordances know whether there is a real
// previous in-app view (vs. the entry point / a deep link). See ./navigation.
installNavigationTracking(router)

router.onError((error, to) => {
  // A tab from before a deploy asked for a route chunk that no longer exists:
  // load the new build straight into the page it was opening.
  if (isStaleChunkError(error) && reloadForNewBuild(to.fullPath)) return
  router.push({
    name: 'error',
    params: {
      code: '500',
      message: 'Something went wrong'
    }
  })
})

export default router