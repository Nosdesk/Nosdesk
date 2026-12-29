/**
 * What Home needs to be the welcome: whether the workspace has never had a
 * ticket, the address it receives mail at, whether it can send a reply, the
 * request form's state, and the first act of each area. Everything here is
 * real state read from the server or the pool; nothing is sample data.
 *
 * The welcome shows while the pool holds no ticket. If a ticket arrives
 * while Home is open (the one its owner just emailed), Home keeps the
 * welcome and shows the ticket in it; the next visit is the dashboard.
 */
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useQueryCache } from '@pinia/colada'
import { useAuthStore } from '@/stores/auth'
import { useSyncTicketsStore } from '@/sync/stores/tickets'
import { useWorkspaceGroupSubscription } from '@/sync/useWorkspaceGroup'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { useWorkspacePortal } from '@/composables/useWorkspacePortal'
import { apiTicketToSync } from '@/sync/stores/tickets'
import { ticketPath } from '@/utils/ticketNumbers'
import { channelsService, type Channel } from '@nosdesk/core/services/channelsService'
import workspaceEmailService from '@nosdesk/core/services/workspaceEmailService'
import ticketService from '@nosdesk/core/services/ticketService'
import { projectService } from '@nosdesk/core/services/projectService'
import { createArticle } from '@nosdesk/core/services/documentationService'
import { adminGuestSettingsService } from '@nosdesk/core/services/publicService'
import { isHostedDeployment } from '@nosdesk/core/services/instanceConfig'
import * as pool from '@nosdesk/core/sync/pool'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { createEmptyAsset } from '@/services/assetService'
import { activeWorkspaceSlug, openControlPlaneSeats } from '@/services/activeWorkspace'
import { docUrl } from '@nosdesk/core/utils/docUrl'
import { extractErrorMessage } from '@/utils/errors'

/**
 * The workspace has never had a ticket, as far as the pool knows. `known`
 * stays false until the first snapshot has landed, so nothing is drawn from
 * an empty pool that is only empty because it has not loaded.
 */
export function useWorkspaceAtZero() {
  const auth = useAuthStore()
  const tickets = useSyncTicketsStore().all()
  const { populated } = useWorkspaceGroupSubscription()
  const known = computed(() => populated.value && !!auth.user?.uuid)
  const atZero = computed(() => known.value && auth.isTechnician && tickets.value.length === 0)

  // Latched for the life of the page: the first ticket arriving does not
  // swap the welcome for the dashboard under the person waiting for it.
  const welcome = ref(false)
  watch(atZero, (zero) => {
    if (zero) welcome.value = true
  }, { immediate: true })

  /** The newest ticket, once one exists. */
  const first = computed(() => {
    const list = tickets.value
    if (!list.length) return null
    return [...list].sort((a, b) => (a.created_at < b.created_at ? 1 : -1))[0]
  })
  return { known, atZero, welcome, first, tickets }
}

/** How the workspace receives mail, and where. */
export type Receiving =
  /** Hosted: the workspace's own address at Nosdesk. */
  | { kind: 'managed'; address: string }
  /** A forwarding address Nosdesk made; the customer forwards to it. */
  | { kind: 'forward'; address: string }
  /** A connected mailbox, read by Nosdesk. */
  | { kind: 'mailbox'; address: string }

export function receivingOf(channels: Channel[]): Receiving | null {
  const live = channels.filter((c) => c.enabled)
  const managed = live.find((c) => c.managed_address)
  if (managed?.managed_address) return { kind: 'managed', address: managed.managed_address }
  const mailbox = live.find((c) => c.provider === 'email_imap' && typeof c.config.username === 'string')
  if (mailbox && typeof mailbox.config.username === 'string' && mailbox.config.username.includes('@')) {
    return { kind: 'mailbox', address: mailbox.config.username }
  }
  const forward = live.find((c) => c.forwarding_address)
  if (forward?.forwarding_address) return { kind: 'forward', address: forward.forwarding_address }
  return null
}

/**
 * The address the workspace receives at, and whether Nosdesk can send a
 * reply from it. Admin reads only: an agent gets `null` for both and the
 * welcome leads with writing the ticket in place.
 */
export function useReceiving() {
  const auth = useAuthStore()
  const admin = computed(() => auth.isAdmin)
  const channels = useWorkspaceQuery({
    key: ['admin-channels-list'],
    query: () => channelsService.list(),
    enabled: admin,
  })
  const server = useWorkspaceQuery({
    key: ['email-config'],
    query: () => workspaceEmailService.getServerConfig(),
    enabled: admin,
  })
  const { portal } = useWorkspacePortal()
  // On Cloud the managed channel row is made by the first inbound message,
  // so a new workspace has none to read. Its address is support@ its own
  // host (`tenant_origin::managed_email_address`), which is the portal's
  // host while no custom domain is set. A stopgap until the server states
  // the address itself.
  const hostedFallback = computed<Receiving | null>(() => {
    const slug = activeWorkspaceSlug()
    if (!isHostedDeployment() || !slug || !portal.value?.portal_url) return null
    const host = new URL(portal.value.portal_url).host
    return host.startsWith(`${slug}.`) ? { kind: 'managed', address: `support@${host}` } : null
  })
  const receiving = computed<Receiving | null>(() => receivingOf(channels.data.value ?? []) ?? hostedFallback.value)
  /** Outgoing mail is set up, so a reply reaches the requester's inbox. */
  const sends = computed<boolean | null>(() => {
    const cfg = server.data.value
    if (!cfg) return null
    return cfg.enabled && cfg.is_configured
  })
  const loaded = computed(() => !admin.value || (channels.status.value !== 'pending' && server.status.value !== 'pending'))
  return { receiving, sends, loaded }
}

/** The public request form: its address, whether it is open, and the switch. */
export function useRequestForm() {
  const auth = useAuthStore()
  const { portal, portalUrl } = useWorkspacePortal()
  const cache = useQueryCache()
  const toast = useToastStore()
  const fluent = useFluent()
  const open = computed(() => portal.value?.request_form_enabled ?? false)
  const url = computed(() => portalUrl('/submit-ticket'))
  const saving = ref(false)
  async function setOpen(next: boolean): Promise<void> {
    if (!auth.isAdmin || saving.value) return
    saving.value = true
    try {
      await adminGuestSettingsService.update({ guest_tickets_enabled: next })
      // The portal query's own key carries no workspace (useWorkspacePortal).
      // eslint-disable-next-line nosdesk/workspace-query-key
      await cache.invalidateQueries({ key: ['workspace-portal'] })
    } catch (err) {
      toast.error(extractErrorMessage(err, fluent.$t('home-welcome-form-error')))
    } finally {
      saving.value = false
    }
  }
  return { open, url, saving, setOpen, canChange: computed(() => auth.isAdmin) }
}

/**
 * The first act of each area, each the same call the area's own page makes.
 * Every one opens what it made, on that thing's own page.
 */
export function useFirstActs() {
  const router = useRouter()
  const toast = useToastStore()
  const fluent = useFluent()
  const busy = ref<string | null>(null)

  async function run(which: string, act: () => Promise<void>, failKey: string): Promise<void> {
    if (busy.value) return
    busy.value = which
    try {
      await act()
    } catch (err) {
      toast.error(extractErrorMessage(err, fluent.$t(failKey)))
    } finally {
      busy.value = null
    }
  }

  /** A ticket with its title, opened on the ticket page to fill in the rest. */
  const ticket = (title: string) =>
    run('ticket', async () => {
      const made = await ticketService.createEmptyTicket()
      const named = title.trim() ? await ticketService.updateTicket(made.id, { title: title.trim() }) : made
      pool.upsert('ticket', named.id, apiTicketToSync(named))
      await router.push(ticketPath(named))
    }, 'home-welcome-ticket-error')

  const project = (name: string) =>
    run('project', async () => {
      const made = await projectService.createProject({ name: name.trim(), description: null, status: 'active' })
      await router.push({ name: 'project-detail', params: { id: String(made.id) } })
    }, 'home-welcome-project-error')

  const page = (title: string) =>
    run('page', async () => {
      const made = await createArticle({ title: title.trim(), status: 'draft' })
      if (!made) throw new Error(fluent.$t('home-welcome-page-error'))
      await router.push(docUrl(made))
    }, 'home-welcome-page-error')

  const asset = () =>
    run('asset', async () => {
      const made = await createEmptyAsset()
      await router.push(`/assets/${made.id}`)
    }, 'home-welcome-asset-error')

  /** Staff are added where Team's own "+" adds them. */
  const staff = () => {
    if (isHostedDeployment()) {
      void openControlPlaneSeats()
      toast.info(fluent.$t('user-mgmt-hosted-add-in-control-plane'))
      return
    }
    void router.push('/users/new')
  }

  return { busy, ticket, project, page, asset, staff }
}

/** `mailto:` for the address, with nothing written in it. */
export const mailto = (address: string): string => `mailto:${address}`
