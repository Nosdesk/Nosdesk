/**
 * STUB on design/settings-search. The real module is on design/setup-flow
 * (same path, same exports): take that file whole when the branches meet.
 * Only the shape is here, so Settings search and Finish setting up are built
 * against it; the step list is empty because its Fluent keys and the
 * `setup-flow` route live on that branch.
 *
 * The setup flow's steps, once (`docs/plans/onboarding-1.2/10-setup-flow.md`).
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
  bodyKey: string
  pendingKey?: string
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
}

export const SETUP_FLOW_STEPS: readonly SetupFlowStep[] = []

/** Whether an admin's workspace steps are offered: only while nothing has
 *  happened in the workspace yet. The second admin of a busy helpdesk is
 *  never asked where requests come in. */
function workspaceStepsOffered(f: SetupFlowFacts): boolean {
  return f.isAdmin && f.setup !== null && f.setup.untouched
}

/** The steps this person walks, in order. */
export function stepsFor(f: SetupFlowFacts): SetupFlowStep[] {
  return SETUP_FLOW_STEPS.filter(
    (s) =>
      (s.audience === 'everyone' || workspaceStepsOffered(f)) && (s.applies?.(f) ?? true),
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

export function stepById(id: string): SetupFlowStep | undefined {
  return SETUP_FLOW_STEPS.find((s) => s.id === id)
}
