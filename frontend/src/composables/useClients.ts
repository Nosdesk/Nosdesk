/**
 * The workspace's clients, as staff see them (location 1.2, P15).
 *
 * Read from the sync pool's `client` rows (name, code, archived), so every
 * label, picker and tree level paints from cache and follows the live
 * stream. A client's notes, domains and counts are read over REST on its
 * own page.
 *
 * Client UI appears only once the workspace has a client, and only for
 * staff: a requester's pool holds their own client, which no screen of
 * theirs shows.
 */
import { computed, type ComputedRef } from 'vue'
import * as pool from '@nosdesk/core/sync/pool'
import { useAggregate } from '@nosdesk/core/sync/composables'
import type { Client, ClientRow } from '@nosdesk/core/types/clients'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'
import { useAuthStore } from '@/stores/auth'

/** A client a write just answered with, into the pool at once: the live
 *  stream brings the same row a moment later and merges over it. */
export function mirrorClient(client: Client): void {
  pool.upsert<ClientRow>('client', client.id, {
    id: client.id,
    name: client.name,
    code: client.code,
    archived_at: client.archived_at,
    updated_at: client.updated_at,
  })
}

export function byClientName(a: { name: string; id: number }, b: { name: string; id: number }): number {
  return a.name.localeCompare(b.name, undefined, { sensitivity: 'base' }) || a.id - b.id
}

export interface UseClients {
  /** Every client the pool holds, archived ones too, by name. */
  all: ComputedRef<ClientRow[]>
  /** Live clients, by name: what a picker offers. */
  live: ComputedRef<ClientRow[]>
  byId: ComputedRef<Map<number, ClientRow>>
  /** Client UI shows: the viewer is staff and the workspace has a client
   *  (an archived one counts, as it does for who sees which sites). */
  shown: ComputedRef<boolean>
  /** A client's name, or null for none or one the pool doesn't hold. */
  nameOf: (id: number | null | undefined) => string | null
  /** Whether a record's Client field shows: staff only, once the workspace
   *  has a client, or while the record names one. A requester's own ticket
   *  carries their client, and never shows it. */
  fieldShown: (holds: boolean) => boolean
}

export function useClients(): UseClients {
  const auth = useAuthStore()
  const { hasClients } = useWorkspaceCapabilities()
  const rows = useAggregate<ClientRow>('client')

  const all = computed(() => [...rows.value].sort(byClientName))
  const live = computed(() => all.value.filter((c) => !c.archived_at))
  const byId = computed(() => new Map(all.value.map((c) => [c.id, c])))
  const shown = computed(() => auth.isTechnician && (hasClients.value || all.value.length > 0))

  return {
    all,
    live,
    byId,
    shown,
    nameOf: (id) => (id == null ? null : (byId.value.get(id)?.name ?? null)),
    fieldShown: (holds) => auth.isTechnician && (shown.value || holds),
  }
}
