/** Development only: fixture sites, clients and jobs as tree rows and pins. */
import type { MapPin } from '@/components/location/types'
import type { TreeRow } from './chrome/TreeList.vue'
import type { Client, Inside, Job, Site } from './fixtures'

/** A site's second line: its town, or why it has no pin, then its counts. */
export function siteRow(s: Site, level = 0): TreeRow {
  const sub = [s.town ?? 'No fixed address', s.counts].filter(Boolean).join(' · ')
  return { id: s.id, level, name: s.name, sub }
}

/** Clients as a level, each open or closed, with their sites under them. */
export function clientRows(clients: Client[], open: string[]): TreeRow[] {
  return clients.flatMap((c) => [
    { id: c.id, level: 0, name: c.name, sub: c.counts, open: open.includes(c.id), group: true },
    ...(open.includes(c.id) ? c.sites.map((s) => siteRow(s, 1)) : []),
  ])
}

/** The locations inside a site, every level open, with asset counts aside. */
export function insideRows(inside: Inside[], level = 0, prefix = 'in'): TreeRow[] {
  return inside.flatMap((n) => {
    const id = `${prefix}/${n.name}`
    return [
      { id, level, name: n.name, aside: String(n.assets), open: n.children ? true : undefined },
      ...(n.children ? insideRows(n.children, level + 1, id) : []),
    ]
  })
}

export function jobRow(j: Job): TreeRow {
  return { id: j.id, level: 0, name: j.title, sub: [j.time, j.town, j.short].filter(Boolean).join(' · ') }
}

export const pinsOf = (sites: Site[]): MapPin[] => sites.flatMap((s) => (s.pin ? [s.pin] : []))
