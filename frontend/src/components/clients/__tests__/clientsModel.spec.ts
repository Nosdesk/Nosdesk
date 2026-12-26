import { describe, expect, it } from 'vitest'
import type { ClientRow } from '@nosdesk/core/types/clients'
import {
  cleanDomain,
  clientCountsText,
  countClients,
  filterClients,
  peopleBySourceText,
  type Translate,
} from '../clientsModel'

// Keys stand in for their words, with the count beside them.
const t: Translate = (key, args) => (args?.count != null ? `${args.count} ${key}` : key)

const client = (id: number, name: string, extra: Partial<ClientRow> = {}): ClientRow => ({
  id,
  name,
  code: null,
  archived_at: null,
  updated_at: '2026-12-01T00:00:00Z',
  ...extra,
})

describe('what each client holds', () => {
  const counts = countClients({
    sites: [{ client_id: 7 }, { client_id: 7 }, { client_id: 7, archived_at: '2026-06-01T00:00:00Z' }, { client_id: null }],
    people: [{ client_id: 7 }, { client_id: 8 }, { client_id: 8, deleted_at: '2026-06-01T00:00:00Z' }],
    assets: [{ client_id: 8 }, { client_id: undefined }],
    openTickets: [{ client_id: 7 }],
  })

  it('counts live sites, people still here, assets and open tickets', () => {
    expect(counts.get(7)).toEqual({ sites: 2, people: 1, assets: 0, openTickets: 1 })
    expect(counts.get(8)).toEqual({ sites: 0, people: 1, assets: 1, openTickets: 0 })
    expect(counts.has(0)).toBe(false)
  })

  it('says it in words, a zero left out', () => {
    expect(clientCountsText(counts.get(7), t)).toBe(
      '2 clients-count-sites · 1 clients-count-people · 1 places-count-open-tickets',
    )
    expect(clientCountsText(undefined, t)).toBe('')
  })
})

describe('finding a client', () => {
  const all = [
    client(1, 'Acme Freight', { code: 'ACME' }),
    client(2, 'Bolt Electrical'),
    client(3, 'Café Rouge', { archived_at: '2026-06-01T00:00:00Z' }),
  ]

  it('matches a name or a code, ignoring case and accents', () => {
    expect(filterClients(all, 'acme', false).map((c) => c.id)).toEqual([1])
    expect(filterClients(all, 'ELEC', false).map((c) => c.id)).toEqual([2])
    expect(filterClients(all, 'cafe', true).map((c) => c.id)).toEqual([3])
  })

  it('leaves archived clients out unless asked', () => {
    expect(filterClients(all, '', false).map((c) => c.id)).toEqual([1, 2])
    expect(filterClients(all, '', true).map((c) => c.id)).toEqual([1, 2, 3])
  })
})

describe('how people joined', () => {
  it('lists each way, the largest first', () => {
    expect(peopleBySourceText({ manual: 3, domain: 8 }, t)).toBe(
      '8 clients-people-source-domain · 3 clients-people-source-manual',
    )
    expect(peopleBySourceText({}, t)).toBe('')
    expect(peopleBySourceText(undefined, t)).toBe('')
  })
})

describe('a domain as typed', () => {
  it('reads as the server stores it', () => {
    expect(cleanDomain(' @Acme.COM. ')).toBe('acme.com')
    expect(cleanDomain('acmefreight.com.au')).toBe('acmefreight.com.au')
  })

  it('is refused when it can’t be a domain', () => {
    expect(cleanDomain('acme')).toBeNull()
    expect(cleanDomain('jo@acme.com')).toBeNull()
    expect(cleanDomain('acme..com')).toBeNull()
    expect(cleanDomain('')).toBeNull()
  })
})
