/**
 * Shared by the Places view specs: a pool of two sites and their locations,
 * and a brief as the server would give it. Fictional throughout.
 */
import * as pool from '@nosdesk/core/sync/pool'
import type { PlaceBrief } from '@nosdesk/core/types/places'

const NOW = '2026-12-01T00:00:00Z'

export function seedPlaces(): void {
  const site = (id: number, name: string, extra: Record<string, unknown> = {}) =>
    pool.upsert('site', id, {
      id,
      name,
      code: null,
      kind: null,
      status: 'active',
      residential: false,
      time_zone: null,
      has_pin: true,
      precision: 'house',
      place_confirmed: true,
      address: '14 Church St, Richmond VIC 3121',
      latitude: -37.8183,
      longitude: 144.998,
      archived_at: null,
      updated_at: NOW,
      ...extra,
    })
  site(1, 'Head office')
  site(2, 'Van 3', { address: null, has_pin: false, precision: null, latitude: null, longitude: null })
  site(3, 'Old depot', { archived_at: NOW })
  const loc = (id: number, parent_id: number | null, name: string, sort_order: number) =>
    pool.upsert('site_location', id, {
      id,
      site_id: 1,
      parent_id,
      name,
      kind: null,
      depth: parent_id == null ? 1 : 2,
      sort_order,
      latitude: null,
      longitude: null,
      archived_at: null,
      updated_at: NOW,
    })
  loc(10, null, 'Level 1', 0)
  loc(13, 10, 'Studio B', 0)
  loc(14, null, 'Level 2', 1)
  pool.upsert('asset', 100, { id: 100, name: 'Camera 1', asset_tag: 'CAM-011', status: 'in_service', site_id: 1, location_id: 13 })
  pool.upsert('asset', 101, { id: 101, name: 'Projector', asset_tag: 'PRJ-009', status: 'in_service', site_id: 1, location_id: 14 })
}

export function seedJob(ticketId: number, number: number, title: string, siteId: number | null, locationId: number | null = null): void {
  pool.upsert('ticket', ticketId, {
    id: ticketId,
    number,
    title,
    workflow_state: { id: 1, name: 'Open', category: 'backlog', color: 'gray' },
    assignee_uuid: null,
    due_date: null,
    start_date: null,
  })
  pool.upsert('ticket_place', ticketId, {
    ticket_id: ticketId,
    site_id: siteId,
    location_id: locationId,
    origin: siteId ? 'site' : 'typed',
    residential: false,
    has_point: true,
    precision: 'house',
    updated_at: NOW,
  })
}

export function brief(overrides: Partial<PlaceBrief> = {}): PlaceBrief {
  return {
    subject: { kind: 'site', id: 1 },
    identity: {
      label: 'Head office',
      site: { id: 1, name: 'Head office', code: null, kind: null, status: 'active', residential: false, archived: false },
      location: null,
      client: null,
      ticket: null,
    },
    where: {
      address: '14 Church St, Richmond VIC 3121',
      street: '14 Church St',
      city: 'Richmond',
      region: 'VIC',
      postal_code: '3121',
      country: 'AU',
      latitude: -37.8183,
      longitude: 144.998,
      precision: 'exact',
      pin_by_hand: false,
      approximate: false,
      time_zone: null,
      residential: false,
    },
    getting_in: { notes: [{ place: 'site', id: 1, name: 'Head office', text: 'Loading dock on Lennox St.' }] },
    here_now: { counts: { assets: 2, open_tickets: 0, standins: 0 }, assets: [], open_tickets: [], standins: [] },
    before: { last_visit: null, jobs: 0, recent: [] },
    hand_off: { apple_maps: 'https://maps.example/a', google_maps: 'https://maps.example/g', place_page: '/places/1', ticket_page: null },
    gaps: [],
    ...overrides,
  }
}
