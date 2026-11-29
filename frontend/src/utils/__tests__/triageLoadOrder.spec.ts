import { expect, it } from 'vitest'
// Loaded first on purpose: the nav badge reaches triage.ts before anything
// imports the built-in views, and builtinViews.ts reads triage.ts.
import { AWAITING_TRIAGE_PREDICATE } from '@nosdesk/core/sync/views/triage'

it('defines the Triage view whichever of triage.ts and builtinViews.ts loads first', async () => {
  const { TRIAGE_VIEW } = await import('@nosdesk/core/sync/views/builtinViews')
  expect(TRIAGE_VIEW.filter.predicate).toBe(AWAITING_TRIAGE_PREDICATE)
})
