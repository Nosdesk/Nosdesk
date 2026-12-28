/**
 * The setup flow's steps, once (`docs/plans/onboarding-1.2/10-setup-flow.md`).
 *
 * A new staff member meets these once, on their first sign-in, the way a new
 * iPhone walks through its essentials: one screen each, every one with "Set
 * up later in Settings". Nothing is recorded as done because a button was
 * pressed. A step whose real state is still open (`pending`) is what
 * "Finish setting up" lists, and it leaves that list when the thing it names
 * is actually true: a phone has the app, a message has arrived.
 *
 * This module is the seam between the flow and Settings: the flow walks
 * `stepsFor()`, and "Finish setting up" shows `pendingSteps()`.
 */
import type { IconName } from '@/components/common/icons'
import type { SetupState } from '@nosdesk/core/services/setupService'

export type SetupFlowStepId =
  | 'language'
  | 'look'
  | 'notifications'
  | 'phone'
  | 'requests'
  | 'team'
  | 'bring-data'
  | 'areas'

/** What the flow knows about the person and their workspace, from the
 *  browser and (for an admin) the Setup state. Never a stored tick. */
export interface SetupFlowFacts {
  isAdmin: boolean
  /** Running inside the Nosdesk phone app. */
  inApp: boolean
  /** `Notification.permission` in this browser, or `unsupported`. */
  notificationPermission: NotificationPermission | 'unsupported'
  /** The admin Setup state; null for staff who may not read it, or before it
   *  loads. */
  setup: SetupState | null
}

export interface SetupFlowStep {
  id: SetupFlowStepId
  /** `admin` steps are the workspace's essentials, offered only while the
   *  workspace is untouched. */
  audience: 'everyone' | 'admin'
  icon: IconName
  /** Fluent keys: `setup-flow-<id>-title`, `-body`, and the row's line in
   *  Finish setting up, `-pending`. */
  titleKey: string
  /** The step's name in Settings search, which shows the same result to
   *  everyone, when `titleKeyFor` would name it differently by role. */
  searchTitleKey?: string
  bodyKey: string
  pendingKey?: string
  /** Replace `titleKey` / `bodyKey` / `pendingKey` when the facts call for
   *  other words (an address to write to, or none yet; an agent, who isn't
   *  told about every new request). */
  titleKeyFor?: (facts: SetupFlowFacts) => string | undefined
  bodyKeyFor?: (facts: SetupFlowFacts) => string | undefined
  pendingKeyFor?: (facts: SetupFlowFacts) => string | undefined
  /** Where the same setting lives in Settings, for search and for "Set up
   *  later in Settings". */
  settingsTo: string
  /** Search words, in no particular language (as the settings registry). */
  keywords: string[]
  /** True while the step's real state is still open. Steps without it never
   *  come back in Finish setting up. */
  pending?: (facts: SetupFlowFacts) => boolean
  /** False hides the step from this person entirely. */
  applies?: (facts: SetupFlowFacts) => boolean
  /** Home's welcome does this step's act (the first ticket, every way one
   *  arrives, each area's first act), and the welcome shows exactly when the
   *  workspace steps are offered: the workspace has no ticket and no import.
   *  So the walk leaves it to the welcome instead of asking twice in a row.
   *  It can still be opened alone from Finish setting up. */
  doneByWelcome?: true
}

const keys = (id: SetupFlowStepId, pending = false) => ({
  titleKey: `setup-flow-${id}-title`,
  bodyKey: `setup-flow-${id}-body`,
  ...(pending ? { pendingKey: `setup-flow-${id}-pending` } : {}),
})

const receivingAddress = (f: SetupFlowFacts) =>
  f.setup?.email.addresses.some((a) => a.enabled && a.address) ?? false

const hasPhone = (f: SetupFlowFacts) => (f.setup?.mobile_app.devices.length ?? 0) > 0

export const SETUP_FLOW_STEPS: readonly SetupFlowStep[] = [
  {
    id: 'language',
    audience: 'everyone',
    icon: 'language',
    ...keys('language'),
    settingsTo: '/profile/settings/language',
    keywords: ['language', 'time zone', 'timezone', 'locale', 'region'],
  },
  {
    id: 'look',
    audience: 'everyone',
    icon: 'paint',
    ...keys('look'),
    settingsTo: '/profile/settings/appearance',
    keywords: ['appearance', 'theme', 'dark mode', 'light mode', 'look'],
  },
  {
    id: 'notifications',
    audience: 'everyone',
    icon: 'bell',
    ...keys('notifications', true),
    settingsTo: '/profile/settings/notifications',
    keywords: ['notifications', 'alerts', 'desktop notifications', 'browser', 'push'],
    // New requests page owners and admins only; an agent hears about the
    // tickets given to them and the people who need them.
    titleKeyFor: (f) => (f.isAdmin ? undefined : 'setup-flow-notifications-title-agent'),
    // True for an admin as well: a new request is when they're needed.
    searchTitleKey: 'setup-flow-notifications-title-agent',
    bodyKeyFor: (f) => (f.isAdmin ? undefined : 'setup-flow-notifications-body-agent'),
    pendingKeyFor: (f) => (f.isAdmin ? undefined : 'setup-flow-notifications-pending-agent'),
    applies: (f) => !f.inApp && f.notificationPermission !== 'unsupported',
    // A phone with the app already reaches them; otherwise this browser is
    // the only way a notification interrupts.
    pending: (f) => f.notificationPermission !== 'granted' && !hasPhone(f),
  },
  {
    id: 'phone',
    audience: 'everyone',
    icon: 'phone',
    ...keys('phone', true),
    settingsTo: '/profile/settings/notifications',
    keywords: ['phone', 'mobile app', 'app', 'iphone', 'android', 'qr', 'download'],
    applies: (f) => !f.inApp,
    // Only an admin's Setup state says whether a phone has the app (doc 10,
    // backend item 2), so for other staff this never claims it's missing.
    pending: (f) => f.setup !== null && !hasPhone(f),
  },
  {
    id: 'requests',
    audience: 'admin',
    icon: 'email',
    ...keys('requests', true),
    // With nowhere to write to yet, the act is connecting a mailbox, not
    // sending yourself a ticket.
    bodyKeyFor: (f) => (receivingAddress(f) ? undefined : 'setup-flow-requests-body-no-address'),
    pendingKeyFor: (f) => (receivingAddress(f) ? undefined : 'setup-flow-requests-pending-no-address'),
    settingsTo: '/admin/setup#setup-email',
    doneByWelcome: true,
    keywords: ['email', 'address', 'mailbox', 'request form', 'first ticket', 'test'],
    pending: (f) => f.setup !== null && f.setup.email.last_received_at === null,
  },
  {
    id: 'team',
    audience: 'admin',
    icon: 'userPlus',
    ...keys('team', true),
    settingsTo: '/users',
    keywords: ['team', 'invite', 'staff', 'agents', 'colleagues'],
    pending: (f) =>
      f.setup !== null && f.setup.team.staff_count <= 1 && f.setup.team.pending_invites === 0,
  },
  {
    id: 'bring-data',
    audience: 'admin',
    icon: 'move',
    ...keys('bring-data'),
    settingsTo: '/admin/data-import',
    keywords: ['import', 'migrate', 'zendesk', 'csv', 'switch', 'move'],
  },
  {
    id: 'areas',
    audience: 'everyone',
    icon: 'home',
    ...keys('areas'),
    settingsTo: '/',
    doneByWelcome: true,
    keywords: [],
  },
]

/** Whether an admin's workspace steps are offered: only while nothing has
 *  happened in the workspace yet. The second admin of a busy helpdesk is
 *  never asked where requests come in. */
function workspaceStepsOffered(f: SetupFlowFacts): boolean {
  return f.isAdmin && f.setup !== null && f.setup.untouched
}

/** The steps this person walks, in order. An admin of a new workspace ends
 *  on Home's welcome, which does the steps marked `doneByWelcome`. */
export function stepsFor(f: SetupFlowFacts): SetupFlowStep[] {
  const welcomeFollows = workspaceStepsOffered(f)
  return SETUP_FLOW_STEPS.filter(
    (s) =>
      (s.audience === 'everyone' || welcomeFollows) &&
      !(welcomeFollows && s.doneByWelcome) &&
      (s.applies?.(f) ?? true),
  )
}

/** What Finish setting up lists: steps whose real state is still open. An
 *  admin step stays listed after the workspace's first ticket only while
 *  its own fact is still open (no message has ever arrived; still alone). */
export function pendingSteps(f: SetupFlowFacts): SetupFlowStep[] {
  return SETUP_FLOW_STEPS.filter(
    (s) =>
      s.pending !== undefined &&
      (s.audience === 'everyone' || f.isAdmin) &&
      (s.applies?.(f) ?? true) &&
      s.pending(f),
  )
}

export function titleKeyOf(s: SetupFlowStep, f: SetupFlowFacts): string {
  return s.titleKeyFor?.(f) ?? s.titleKey
}

export function bodyKeyOf(s: SetupFlowStep, f: SetupFlowFacts): string {
  return s.bodyKeyFor?.(f) ?? s.bodyKey
}

export function pendingKeyOf(s: SetupFlowStep, f: SetupFlowFacts): string {
  return s.pendingKeyFor?.(f) ?? s.pendingKey ?? s.titleKey
}

export function stepById(id: string): SetupFlowStep | undefined {
  return SETUP_FLOW_STEPS.find((s) => s.id === id)
}
