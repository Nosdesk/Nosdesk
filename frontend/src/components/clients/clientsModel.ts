/**
 * Clients as the screens read them (location 1.2, P15): what each client
 * holds, counted from the sync pool, and the words for those counts.
 *
 * Everything here comes from rows the pool already carries with their
 * `client_id` (sites, people, assets, tickets), so the Clients list and a
 * client's page paint at once. Pure, so the specs test it and the views
 * stay thin.
 */
import type { ClientRow, ClientSource } from '@nosdesk/core/types/clients'

export type Translate = (key: string, args?: Record<string, string | number>) => string

export interface ClientCount {
  sites: number
  people: number
  assets: number
  openTickets: number
}

interface Owned {
  client_id?: number | null
}

const EMPTY: ClientCount = { sites: 0, people: 0, assets: 0, openTickets: 0 }

/** What each client holds now: its live sites, its people (not deleted),
 *  its assets and its open tickets. */
export function countClients(input: {
  sites: readonly (Owned & { archived_at?: string | null })[]
  people: readonly (Owned & { deleted_at?: string | null })[]
  assets: readonly Owned[]
  openTickets: readonly Owned[]
}): Map<number, ClientCount> {
  const counts = new Map<number, ClientCount>()
  const bump = (id: number | null | undefined, field: keyof ClientCount) => {
    if (id == null) return
    const count = counts.get(id) ?? { ...EMPTY }
    count[field] += 1
    counts.set(id, count)
  }
  for (const site of input.sites) if (!site.archived_at) bump(site.client_id, 'sites')
  for (const person of input.people) if (!person.deleted_at) bump(person.client_id, 'people')
  for (const asset of input.assets) bump(asset.client_id, 'assets')
  for (const ticket of input.openTickets) bump(ticket.client_id, 'openTickets')
  return counts
}

/** Counts in words, a zero left out: "3 sites · 12 people · 2 open tickets". */
export function clientCountsText(count: ClientCount | undefined, t: Translate): string {
  if (!count) return ''
  const parts: string[] = []
  if (count.sites) parts.push(t('clients-count-sites', { count: count.sites }))
  if (count.people) parts.push(t('clients-count-people', { count: count.people }))
  if (count.assets) parts.push(t('places-count-assets', { count: count.assets }))
  if (count.openTickets) parts.push(t('places-count-open-tickets', { count: count.openTickets }))
  return parts.join(' · ')
}

function folded(text: string): string {
  return text.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase()
}

/** The clients a Find matches, by name or code; archived ones only when
 *  asked. */
export function filterClients(
  clients: readonly ClientRow[],
  query: string,
  showArchived: boolean,
): ClientRow[] {
  const needle = folded(query.trim())
  return clients.filter(
    (c) =>
      (showArchived || !c.archived_at) &&
      (!needle || [c.name, c.code].some((v) => v && folded(v).includes(needle))),
  )
}

/** How the people of a client came to belong to it, in words, largest
 *  first: "8 joined by their address's domain · 3 added by staff". */
export function peopleBySourceText(
  bySource: Partial<Record<ClientSource, number>> | undefined,
  t: Translate,
): string {
  if (!bySource) return ''
  const order: ClientSource[] = ['domain', 'manual', 'import', 'directory']
  return order
    .filter((source) => (bySource[source] ?? 0) > 0)
    .sort((a, b) => (bySource[b] ?? 0) - (bySource[a] ?? 0))
    .map((source) => t(`clients-people-source-${source}`, { count: bySource[source]! }))
    .join(' · ')
}

/** A domain as someone types it, as the server will store it, or null when
 *  it can't be one. The server checks it again and has the last word. */
export function cleanDomain(raw: string): string | null {
  const d = raw.trim().replace(/^@+/, '').replace(/\.$/, '').toLowerCase()
  if (!d || d.length > 253) return null
  return /^(?=.{1,253}$)([a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z][a-z0-9-]{0,62}$/.test(d) ? d : null
}
