import { describe, expect, it } from 'vitest'
import {
  resolveIn,
  type RegionalContext,
  type RegionalSettings,
  type WorkspaceRegion,
} from '@nosdesk/core/services/regionalService'
// The shared case table, which the server's tests read too
// (services/regional.rs), so both sides resolve alike.
import tableJson from '../../../../backend/tests/fixtures/regional_resolve.json?raw'

interface Case {
  name: string
  workspace: WorkspaceRegion
  context: RegionalContext
  country: RegionalSettings['country']
  currency: RegionalSettings['currency']
}

const table = JSON.parse(tableJson) as {
  countries: Record<string, string | null>
  cases: Case[]
}
const COUNTRIES = new Map(Object.entries(table.countries))

describe('resolveIn', () => {
  it('has cases to check', () => {
    expect(table.cases.length).toBeGreaterThan(0)
  })

  it.each(table.cases.map((c) => [c.name, c] as const))('%s', (_name, c) => {
    expect(resolveIn(c.workspace, c.context, COUNTRIES)).toEqual({
      country: c.country,
      currency: c.currency,
    })
  })
})
