/**
 * Whether a person is offered the setup flow on landing.
 *
 * The flow runs once: on the first sign-in of someone new. When they finish
 * it or leave it ("Skip setup"), it never opens by itself again; Finish
 * setting up in Settings is the way back.
 *
 * CONCEPT: "once" is kept in this browser's storage, per person and
 * workspace, and only people created in the last `NEW_PERSON_DAYS` are
 * offered it, so an upgrade never sends existing staff through it. The
 * shipped version keeps it on the server (`user_preferences.setup_flow_at`,
 * backfilled for everyone who exists when it lands; doc 10, backend item 1).
 */
const NEW_PERSON_DAYS = 14

export interface SetupFlowPerson {
  uuid: string
  created_at?: string
  /** Only staff (owner, admin, agent) see the flow: a `member` is a requester, whose place is the portal. */
  workspace_role?: string | null
}

function storageKey(personUuid: string, workspace: string | null): string {
  return `nosdesk-setup-flow:${workspace ?? '-'}:${personUuid}`
}

export function setupFlowLeftAt(personUuid: string, workspace: string | null): string | null {
  try {
    return localStorage.getItem(storageKey(personUuid, workspace))
  } catch {
    return null
  }
}

/** The person finished the flow or left it. */
export function markSetupFlowLeft(
  personUuid: string,
  workspace: string | null,
  at: Date = new Date(),
): void {
  try {
    localStorage.setItem(storageKey(personUuid, workspace), at.toISOString())
  } catch {
    // Private mode: the flow may be offered again next time, which is the
    // lesser harm.
  }
}

export function shouldOfferSetupFlow(
  person: SetupFlowPerson,
  workspace: string | null,
  now: Date = new Date(),
): boolean {
  const role = person.workspace_role
  if (role !== 'owner' && role !== 'admin' && role !== 'agent') return false
  if (setupFlowLeftAt(person.uuid, workspace)) return false
  if (!person.created_at) return false
  const created = new Date(person.created_at).getTime()
  if (Number.isNaN(created)) return false
  return now.getTime() - created <= NEW_PERSON_DAYS * 24 * 60 * 60 * 1000
}
