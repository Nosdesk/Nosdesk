/**
 * What each client holds, from the sync pool (location 1.2, P15): its
 * sites, its people, its assets and its open tickets, each carrying its
 * `client_id`. The Clients list counts them and a client's page lists
 * them, with nothing to wait for. Staff only: a requester's pool holds no
 * other client's rows, and no screen of theirs reads this.
 */
import { computed, type ComputedRef } from 'vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import type { SiteRow } from '@nosdesk/core/types/places'
import { coarseStatusBucket } from '@nosdesk/core/types/workflow'
import type { SyncTicket } from '@/sync/stores/tickets'
import { countClients, type ClientCount } from '@/components/clients/clientsModel'

/** A person as the pool holds them, as far as clients read them. */
export interface ClientPerson {
  uuid: string
  name: string
  email?: string | null
  avatar_thumb?: string | null
  workspace_role?: string | null
  client_id?: number | null
  deleted_at?: string | null
}

/** An asset as the pool holds it, as far as clients read it. */
export interface ClientAsset {
  id: number
  name: string
  asset_tag?: string | null
  status?: string | null
  client_id?: number | null
  site_id?: number | null
}

export function isOpenTicket(ticket: SyncTicket): boolean {
  const category = ticket.workflow_state?.category
  return !category || coarseStatusBucket(category) !== 'closed'
}

export interface UseClientHoldings {
  sites: ComputedRef<SiteRow[]>
  people: ComputedRef<ClientPerson[]>
  assets: ComputedRef<ClientAsset[]>
  openTickets: ComputedRef<SyncTicket[]>
  counts: ComputedRef<Map<number, ClientCount>>
}

export function useClientHoldings(): UseClientHoldings {
  const sites = useAggregate<SiteRow>('site')
  const people = useAggregate<ClientPerson>('user')
  const assets = useAggregate<ClientAsset>('asset')
  const tickets = useAggregate<SyncTicket>('ticket')
  const openTickets = computed(() => tickets.value.filter(isOpenTicket))
  const counts = computed(() =>
    countClients({ sites: sites.value, people: people.value, assets: assets.value, openTickets: openTickets.value }),
  )
  return { sites, people, assets, openTickets, counts }
}
