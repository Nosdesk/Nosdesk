/**
 * The ticket list's free-text search: a ticket matches when the text is
 * in its title, starts its number (`#12` or `12`), or is in its
 * requester's name or email. The requester is looked up in the sync pool,
 * which holds every workspace user.
 */
import * as pool from '../pool'
import type { CardData } from './types'

interface PoolUser {
  name?: string | null
  email?: string | null
}

/** Whether `card` matches `query`, which is trimmed and lower-cased. */
export function matchesTicketSearch(card: CardData, query: string): boolean {
  if (query === '') return true
  if (card.title.toLowerCase().includes(query)) return true
  const digits = query.startsWith('#') ? query.slice(1) : query
  if (/^\d+$/.test(digits) && String(card.number).startsWith(digits)) return true
  if (card.requester_uuid) {
    const requester = pool.get<PoolUser>('user', card.requester_uuid)
    if (requester?.name?.toLowerCase().includes(query)) return true
    if (requester?.email?.toLowerCase().includes(query)) return true
  }
  return false
}
