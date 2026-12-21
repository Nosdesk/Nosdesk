/**
 * The one way to read a person from the sync pool.
 *
 * A person's pool row is not ready to show. An erased person keeps their row
 * with an empty name and `erased_at` set, so a screen that reads the row and
 * prints `.name` prints nothing: a ticket looked as though it had no
 * requester. Every read goes through `personFromRow`, which settles what the
 * person is called ("Erased person" included), so callers print `person.name`
 * and are right.
 *
 * Anything that acts on the person rather than showing them (offering them in
 * a list, writing their name into a reply) asks `isErased(person)`: the label
 * is not their name.
 *
 * `frontend/scripts/check-person-reads.mjs` refuses a raw pool read of a
 * `user` anywhere else.
 */
import { computed, type ComputedRef, type MaybeRefOrGetter } from 'vue'
import * as pool from './pool'
import { useReference } from './composables'
import type { User } from '../types/user'
import { isErased, personName } from '../utils/personName'

/** What the pool holds of a person: the fields bootstrap streams. */
type PersonRow = Pick<User, 'uuid'> &
  Partial<
    Pick<
      User,
      | 'name'
      | 'email'
      | 'platform_role'
      | 'workspace_role'
      | 'pronouns'
      | 'avatar_url'
      | 'avatar_thumb'
      | 'erased_at'
    >
  >

/** A person, ready to show. */
export interface Person {
  uuid: string
  /** What to call them: "Erased person" for an erased one. Empty only when
   *  the row carries no name. */
  name: string
  email: string
  platform_role: User['platform_role']
  workspace_role: User['workspace_role']
  pronouns: string | null
  avatar_url: string | null
  avatar_thumb: string | null
  erased_at: string | null
}

function personFromRow(row: PersonRow): Person {
  const erased = isErased(row)
  return {
    uuid: row.uuid,
    name: personName(row),
    email: row.email ?? '',
    platform_role: row.platform_role ?? 'user',
    workspace_role: row.workspace_role ?? null,
    pronouns: row.pronouns ?? null,
    avatar_url: erased ? null : (row.avatar_url ?? null),
    avatar_thumb: erased ? null : (row.avatar_thumb ?? null),
    erased_at: row.erased_at ?? null,
  }
}

/** The person if the pool holds them, without fetching. Reactive inside a
 *  computed, like any pool read. */
export function readPerson(uuid: string | null | undefined): Person | null {
  if (!uuid) return null
  const row = pool.get<PersonRow>('user', uuid)
  return row ? personFromRow(row) : null
}

/** The person, live, fetched when the pool doesn't hold them yet. */
export function usePerson(uuid: MaybeRefOrGetter<string | null | undefined>): ComputedRef<Person | null> {
  const row = useReference<PersonRow>('user', uuid)
  return computed(() => (row.value ? personFromRow(row.value) : null))
}
