/**
 * The name to show for a person. An erased person keeps their row as a
 * tombstone with no name, and an author the app can't find any more is shown
 * the same way: both read "Erased person", from one catalogue key, wherever
 * a person is shown.
 */
import { translate } from '../i18n'

export interface NamedPerson {
  name?: string | null
  erased_at?: string | null
}

/** The label for a person who was erased, or whose record is gone. */
export function erasedPersonLabel(): string {
  return translate('person-erased', undefined, 'Erased person')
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
