import { describe, expect, it } from 'vitest'
import { TRIAGE_VIEW } from '@nosdesk/core/sync/views/builtinViews'
import { buildPredicate } from '@nosdesk/core/sync/views/filter'
import {
  countAwaitingTriage,
  isAwaitingTriage,
  type TriageFields,
} from '@nosdesk/core/sync/views/triage'
import type { CardData } from '@nosdesk/core/sync/views/types'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'
// The shared case table, which the server's tests read too
// (services/triage.rs), so both sides give the same verdict.
import casesJson from '../../../../backend/tests/fixtures/awaiting_triage.json?raw'

type Triage = CardData['triage_state']
type Approval = CardData['approval_state']

let nextId = 1

function card(
  category: WorkflowStateCategory,
  triage_state: Triage,
  approval_state: Approval = null,
): CardData {
  const id = nextId++
  return {
    id,
    number: id,
    title: `Ticket ${id}`,
    workflow_state: { id, name: category, category, color: 'gray' },
    priority: 'none',
    assignee_uuid: null,
    triage_state,
    approval_state,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
  }
}

const SHOWN = { approvalsHeld: false }
const HELD = { approvalsHeld: true }

interface Case {
  category: WorkflowStateCategory
  triage_state: Triage
  approval_state: Approval
  awaiting: boolean
  held: boolean
}
const CASES = (JSON.parse(casesJson) as { cases: Case[] }).cases

describe('isAwaitingTriage', () => {
  it('has cases to check', () => {
    expect(CASES.length).toBeGreaterThan(0)
  })

  it.each(CASES.map((c) => [c.category, c.triage_state, c.approval_state, c] as const))(
    '%s / %s / approval %s',
    (_category, _triage, _approval, c) => {
      const t = card(c.category, c.triage_state, c.approval_state)
      expect(isAwaitingTriage(t, SHOWN)).toBe(c.awaiting)
      expect(isAwaitingTriage(t, HELD)).toBe(c.held)
    },
  )

  it('reads a pool row that has no workflow state yet as not awaiting', () => {
    const row: TriageFields = { workflow_state: null, triage_state: 'untriaged' }
    expect(isAwaitingTriage(row, SHOWN)).toBe(false)
  })

  it('reads a row without a triage field as not in the triage flow', () => {
    const row: TriageFields = { workflow_state: { category: 'backlog' } }
    expect(isAwaitingTriage(row, SHOWN)).toBe(false)
  })
})

describe('the Triage view', () => {
  const keep = buildPredicate(TRIAGE_VIEW.filter, { currentUserUuid: 'me' })

  it('lists an untriaged request in Backlog, as inbound mail opens one', () => {
    const emailed = card('backlog', 'untriaged')
    const handled = card('backlog', 'triaged')
    const staffMade = card('backlog', null)
    expect([emailed, handled, staffMade].filter(keep)).toEqual([emailed])
  })

  it('lists exactly what the shared definition counts', () => {
    const pool = [
      card('backlog', 'untriaged'),
      card('active', 'untriaged'),
      card('triage', null),
      card('triage', 'triaged'),
      card('done', 'untriaged'),
      card('backlog', null),
    ]
    expect(pool.filter(keep).length).toBe(countAwaitingTriage(pool, SHOWN))
    expect(pool.filter(keep)).toEqual(pool.filter((c) => isAwaitingTriage(c, SHOWN)))
  })
})
