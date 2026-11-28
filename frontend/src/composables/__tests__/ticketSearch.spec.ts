import { afterEach, describe, expect, it } from 'vitest'
import * as pool from '@nosdesk/core/sync/pool'
import { useTicketsFilters } from '@/composables/useTicketsFilters'
import type { CardData } from '@nosdesk/core/sync/views/types'

function card(id: number, title: string, requester_uuid: string | null = null): CardData {
  return {
    id,
    number: id,
    title,
    workflow_state: { id: 1, name: 'Open', category: 'active', color: 'gray' },
    priority: 'none',
    requester_uuid,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
  }
}

afterEach(() => pool.reset())

describe('the list search', () => {
  const cards = [card(1204, 'Printer jam', 'req-1'), card(87, 'VPN drops', 'req-2'), card(12, 'Laptop')]

  function search(text: string): number[] {
    const filters = useTicketsFilters()
    filters.title.value = text
    return cards.filter(filters.predicate.value).map((c) => c.id)
  }

  it('matches the title', () => {
    expect(search('printer')).toEqual([1204])
  })

  it('matches the start of the ticket number, with or without #', () => {
    expect(search('#12')).toEqual([1204, 12])
    expect(search('87')).toEqual([87])
  })

  it("matches the requester's name or email", () => {
    pool.upsert('user', 'req-2', { uuid: 'req-2', name: 'Dana Whitlock', email: 'dana@plumbing.example' })
    expect(search('whitlock')).toEqual([87])
    expect(search('plumbing.example')).toEqual([87])
  })
})
