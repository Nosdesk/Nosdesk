/**
 * Whether a person is offered the setup flow on landing, in its two parts
 * (`setupFlowSteps.ts`): their own, once per account, and the workspace's,
 * once per workspace for the first admin to get there.
 *
 * The workspace part is stamped on the workspace
 * (`site_settings.workspace_setup_at`, `POST /api/admin/setup/workspace-done`)
 * when an admin finishes or leaves a walk that offered it; after that no
 * admin is walked through it again (`workspacePartOffered`).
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
import { setupService } from '@nosdesk/core/services/setupService'
import { workspaceStepsOffered } from './setupFlowSteps'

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

/** Whether the workspace part is still offered, per workspace, as last
 *  read this session. Only an admin reads it, and once it says no it is
 *  never asked again: the stamp is never taken back, so a no is also kept in
 *  this browser and a later landing doesn't wait on Setup to learn it. */
const workspacePart = new Map<string, boolean>()
const DONE_PREFIX = 'nosdesk-workspace-set-up:'

function rememberWorkspaceDone(key: string): void {
  workspacePart.set(key, false)
  try {
    localStorage.setItem(`${DONE_PREFIX}${key}`, '1')
  } catch {
    // This session still remembers it.
  }
}

function knownWorkspaceDone(key: string): boolean {
  if (workspacePart.get(key) === false) return true
  try {
    return localStorage.getItem(`${DONE_PREFIX}${key}`) === '1'
  } catch {
    return false
  }
}

/** Whether an admin landing in `workspace` is offered the workspace part:
 *  nobody has walked it and the workspace is untouched. Reads Setup once a
 *  session while it is still offered; a failed read offers nothing. */
export async function workspacePartOffered(workspace: string | null): Promise<boolean> {
  const key = workspace ?? '-'
  if (knownWorkspaceDone(key)) return false
  try {
    const setup = await setupService.get()
    const offered = workspaceStepsOffered({
      isAdmin: true,
      personalPending: false,
      inApp: false,
      notificationPermission: 'unsupported',
      setup,
    })
    if (offered) workspacePart.set(key, true)
    else rememberWorkspaceDone(key)
    return offered
  } catch {
    return false
  }
}

/** Stamp the workspace part as done for `workspace`: an admin finished or
 *  left a walk that offered it. Stops the offer here at once. */
export async function recordWorkspaceSetUp(workspace: string | null): Promise<void> {
  rememberWorkspaceDone(workspace ?? '-')
  try {
    await setupService.markWorkspaceDone()
  } catch (error) {
    // The next admin may be walked through it again, which is the lesser
    // harm; the offer stays off in this session.
    logger.warn('Could not record the workspace setup as done', { error })
  }
}

/** For tests: forget what this session read. */
export function forgetWorkspacePart(): void {
  workspacePart.clear()
}
