/**
 * People the server was asked for and didn't return: a key the viewer may
 * not know of (a requester's client holds only the staff and the people
 * their records name), or one that no longer resolves. A person renderer
 * shows these by the "Someone" label rather than a blank name or a
 * skeleton that never settles. A later fetch that finds the person takes
 * them off the list. A failed request marks no one.
 */
import { reactive } from 'vue'

const unresolved = reactive(new Set<string>())

/** Record the outcome of a user fetch for `asked`: absent from `found`. */
export function noteUserFetch(asked: readonly string[], found: readonly string[]): void {
  const got = new Set(found)
  for (const uuid of asked) {
    if (got.has(uuid)) unresolved.delete(uuid)
    else unresolved.add(uuid)
  }
}

/** Whether the server said it has no one by this key for this viewer. */
export function isUnresolvedUser(uuid: string | null | undefined): boolean {
  return !!uuid && unresolved.has(uuid)
}

/** Forget every outcome (sign-out, workspace switch, tests). */
export function resetUnresolvedUsers(): void {
  unresolved.clear()
}
