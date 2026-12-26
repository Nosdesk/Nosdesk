/**
 * A place's timeline entry, put into words. One sentence for what happened
 * and a line of facts under it, on the asset timeline's grid so the two
 * read as one system.
 *
 * Entries name places and never print a street address: a timeline that
 * said where a home was would undo an erasure (principle 11). The labels a
 * move carries are name paths, which is all that is used here.
 */
import type { RouteLocationRaw } from 'vue-router'
import type { PlaceEditChange, PlaceTimelineEntry, PlaceTimelineSource } from '@nosdesk/core/types/places'
import { ticketRoute } from '@nosdesk/core/utils/ticketRoutes'
import type { Translate } from './placesModel'

export interface TimelineFact {
  key: string
  text: string
  to?: RouteLocationRaw
}

export interface TimelineLine {
  /** The sentence. */
  text: string
  /** A ticket's number, set apart so it lines up in tabular figures. */
  number?: number
  to?: RouteLocationRaw
  /** A record or a ticket reads in the primary weight; a move, a marker or
   *  an edit in the secondary, as on an asset's timeline. */
  strong: boolean
  facts: TimelineFact[]
}

/** The filter chips, in order; each names the sources it asks for. `edit`
 *  reaches only readers of the audit log, and the server leaves it out for
 *  anyone else. */
export const TIMELINE_FILTERS: { id: string; sources?: PlaceTimelineSource[] }[] = [
  { id: 'all' },
  { id: 'moves', sources: ['move'] },
  // The swap history: each span's start and end.
  { id: 'standins', sources: ['standin'] },
  { id: 'tickets', sources: ['ticket'] },
  { id: 'work', sources: ['record'] },
  { id: 'changes', sources: ['edit', 'marker'] },
]

/** The last name of a path: "Head office › Level 1 › Studio B" is Studio B
 *  to someone already reading Head office's page. */
function leaf(label: string | null | undefined): string | null {
  if (!label) return null
  const parts = label.split('›').map((p) => p.trim()).filter(Boolean)
  return parts.at(-1) ?? null
}

function assetName(asset: { id: number; name?: string; asset_tag?: string | null }, t: Translate): string {
  return asset.name ?? asset.asset_tag ?? t('places-timeline-an-asset')
}

const CHANGE_ORDER: PlaceEditChange[] = [
  'name',
  'address',
  'pin',
  'notes',
  'code',
  'kind',
  'status',
  'time_zone',
  'residential',
  'external_ref',
  'parent',
]

export function timelineLine(entry: PlaceTimelineEntry, t: Translate, siteName: string): TimelineLine {
  switch (entry.source) {
    case 'move': {
      const asset = assetName(entry.data.asset, t)
      const to: RouteLocationRaw = `/assets/${entry.data.asset.id}`
      const from = entry.data.from?.label ?? null
      const dest = entry.data.to?.label ?? null
      const facts: TimelineFact[] = []
      let text: string
      if (entry.kind === 'in') {
        // Where it came from is another place; where it landed is inside this one.
        text = from ? t('places-timeline-arrived-from', { asset, from }) : t('places-timeline-arrived', { asset })
        const where = leaf(dest)
        if (where && where !== siteName) facts.push({ key: 'where', text: where })
      } else if (entry.kind === 'out') {
        text = dest ? t('places-timeline-left-for', { asset, to: dest }) : t('places-timeline-left', { asset })
        const where = leaf(from)
        if (where && where !== siteName) facts.push({ key: 'where', text: where })
      } else {
        const where = leaf(dest)
        text = where ? t('places-timeline-moved-to', { asset, to: where }) : t('places-timeline-moved', { asset })
        const was = leaf(from)
        if (was && was !== where) facts.push({ key: 'from', text: t('places-timeline-from', { from: was }) })
      }
      if (entry.data.note) facts.push({ key: 'note', text: entry.data.note })
      return { text, to, strong: false, facts }
    }
    case 'record': {
      const asset = assetName(entry.data.asset, t)
      const summary = 'summary' in entry.data ? entry.data.summary : null
      const facts: TimelineFact[] = [{ key: 'asset', text: asset, to: `/assets/${entry.data.asset.id}` }]
      if ('location' in entry.data && entry.data.location) facts.push({ key: 'where', text: entry.data.location })
      return {
        text: summary ?? t('places-timeline-work', { asset }),
        to: `/assets/${entry.data.asset.id}`,
        strong: true,
        facts,
      }
    }
    case 'ticket': {
      const ticket = entry.data
      const facts: TimelineFact[] = []
      if (ticket.state?.name) facts.push({ key: 'state', text: ticket.state.name })
      const where = leaf(ticket.place.label)
      if (where && where !== siteName && ticket.place.location_id != null) facts.push({ key: 'where', text: where })
      return {
        text: ticket.title ?? t('places-timeline-a-ticket'),
        number: ticket.number,
        to: ticket.number != null ? ticketRoute(ticket.number) : undefined,
        strong: true,
        facts,
      }
    }
    case 'marker':
      return {
        text: entry.data.location_id == null ? t('places-timeline-added') : t('places-timeline-location-added', { name: entry.data.name }),
        strong: false,
        facts: [],
      }
    case 'standin': {
      // One span, as the site saw it: the original left and something
      // stood in where it was, then stopped. A span opened with a repair
      // record says the original left for repair; the site is not told
      // more than the span knows, so the end doesn't claim the original is
      // back (its own arrival is a row of its own).
      const span = entry.data
      const original = assetName(span.original, t)
      const standin = span.standin ? assetName(span.standin, t) : (span.standin_label ?? t('places-timeline-an-asset'))
      const facts: TimelineFact[] = []
      const where = leaf(span.place?.label)
      if (where && where !== siteName) facts.push({ key: 'where', text: where })
      if (entry.kind === 'ended') facts.push({ key: 'days', text: t('places-timeline-standin-days', { count: span.days }) })
      let text: string
      if (entry.kind === 'started') {
        text =
          span.record_id != null
            ? t('places-timeline-standin-left-for-repair', { standin, original })
            : t('places-timeline-standin-started', { standin, original })
      } else if (span.end_reason === 'became_replacement') {
        text = t('places-timeline-standin-became-replacement', { standin, original })
      } else {
        text = t('places-timeline-standin-ended', { standin, original })
      }
      return {
        text,
        to: `/assets/${span.standin?.id ?? span.original.id}`,
        strong: false,
        facts,
      }
    }
    case 'edit': {
      const changes = entry.data.changes
      if (changes.includes('archived')) return { text: t('places-timeline-archived'), strong: false, facts: [] }
      if (changes.includes('restored')) return { text: t('places-timeline-restored'), strong: false, facts: [] }
      const words = CHANGE_ORDER.filter((c) => changes.includes(c)).map((c) => t(`places-change-${c.replace('_', '-')}`))
      return {
        text: words.length ? t('places-timeline-changed', { what: words.join(', ') }) : t('places-timeline-edited'),
        strong: false,
        facts: [],
      }
    }
  }
}
