/**
 * Whether a person is offered the setup flow on landing.
 *
 * The flow runs once per account: until the person finishes it or leaves it
 * ("Skip setup"), their own session says it's pending
 * (`setup_flow_pending`, from `user_preferences.setup_flow_at`). After that
 * it never opens by itself again, in any browser; Finish setting up in
 * Settings is the way back.
 *
 * Everyone who existed when the column landed was marked done by its
 * migration, so an upgrade sends nobody through it, and only people created
 * since start pending. An earlier build kept "done" in this browser's
 * storage instead (`nosdesk-setup-flow:<workspace>:<person>`); that marker
 * still counts, and is carried up to the account once
 * (`carryOverLegacySetupFlowMark`).
 */
import userService from '@/services/userService'
import { logger } from '@nosdesk/core/utils/logger'

export interface SetupFlowPerson {
  uuid: string
  /** Only `true` offers the flow: it is absent from any response but the
   *  person's own session. */
  setup_flow_pending?: boolean
  /** Only staff (owner, admin, agent) see the flow: a `member` is a requester, whose place is the portal. */
  workspace_role?: string | null
}

const LEGACY_PREFIX = 'nosdesk-setup-flow:'

function legacyKeys(personUuid: string): string[] {
  const keys: string[] = []
  try {
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i)
      if (key?.startsWith(LEGACY_PREFIX) && key.endsWith(`:${personUuid}`)) keys.push(key)
    }
  } catch {
    // Storage unavailable: there is no marker to read.
  }
  return keys
}

/** This browser's "done" marker, from the earlier build or from a write
 *  that failed, for any workspace. */
export function hasLegacySetupFlowMark(personUuid: string): boolean {
  return legacyKeys(personUuid).length > 0
}

function clearLegacySetupFlowMarks(personUuid: string): void {
  try {
    legacyKeys(personUuid).forEach((k) => localStorage.removeItem(k))
  } catch {
    // Nothing to clear.
  }
}

/** Stands in for the account's record until the record is written: set when
 *  the write fails, so this browser doesn't offer the flow again meanwhile,
 *  and carried up on a later landing. */
function markInThisBrowser(personUuid: string): void {
  try {
    localStorage.setItem(`${LEGACY_PREFIX}-:${personUuid}`, new Date().toISOString())
  } catch {
    // Private mode: the flow may be offered again in this browser, which is
    // the lesser harm.
  }
}

export function shouldOfferSetupFlow(person: SetupFlowPerson): boolean {
  const role = person.workspace_role
  if (role !== 'owner' && role !== 'admin' && role !== 'agent') return false
  if (person.setup_flow_pending !== true) return false
  return !hasLegacySetupFlowMark(person.uuid)
}

/** Record on the account that the person finished or left the flow. The
 *  person in hand (the signed-in user) stops being offered it at once; if
 *  the write fails, this browser remembers it until a later landing carries
 *  it up. */
export async function recordSetupFlowDone(person: SetupFlowPerson): Promise<void> {
  person.setup_flow_pending = false
  const saved = await userService.updateUser(person.uuid, { setup_flow_done: true })
  if (saved) {
    clearLegacySetupFlowMarks(person.uuid)
  } else {
    logger.warn('Could not record the setup flow as done; keeping it in this browser')
    markInThisBrowser(person.uuid)
  }
}

/** A browser marker, carried up to the account once: the person is still
 *  pending there but finished or left the flow in this browser. */
export function carryOverLegacySetupFlowMark(person: SetupFlowPerson): void {
  if (person.setup_flow_pending !== true || !hasLegacySetupFlowMark(person.uuid)) return
  void recordSetupFlowDone(person)
}
