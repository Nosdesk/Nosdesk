/**
 * The name to show for a person. An erased person keeps their row as a
 * tombstone with no name and `erased_at` set; that, and only that, reads
 * "Erased person", from one catalogue key, wherever a person is shown. A
 * person the app hasn't loaded or can't find is not erased: callers pass
 * their own fallback for that.
 */
import { translate } from '../i18n'

export interface NamedPerson {
  name?: string | null
  erased_at?: string | null
}

/** The label for a person who was erased. */
export function erasedPersonLabel(): string {
  return translate('person-erased', undefined, 'Erased person')
}

/**
 * The label for a person the app doesn't hold and has no name for: someone a
 * requester may not know of, named by key in something they can read.
 */
export function unseenPersonLabel(): string {
  return translate('person-unseen', undefined, 'Someone')
}

/** Whether the person was erased. */
export function isErased(person: NamedPerson | null | undefined): boolean {
  return !!person?.erased_at
}

/**
 * The person's display name: "Erased person" for an erased one, otherwise
 * their name, or `fallback` when the row carries none.
 */
export function personName(person: NamedPerson | null | undefined, fallback = ''): string {
  if (isErased(person)) return erasedPersonLabel()
  return person?.name || fallback
}
