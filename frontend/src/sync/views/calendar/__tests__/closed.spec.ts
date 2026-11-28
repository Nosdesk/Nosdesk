import { describe, expect, it } from 'vitest'
import { isClosed, isLate } from '@nosdesk/core/sync/views/calendar'
import type { Day } from '@nosdesk/core/utils/ticketDates'
import type { CardData } from '@nosdesk/core/sync/views/types'
import type { WorkflowStateCategory } from '@nosdesk/core/types/workflow'

function job(category: WorkflowStateCategory): CardData {
  return {
    id: 3,
    number: 3,
    title: 'Boiler service',
    workflow_state: { id: 9, name: category, category, color: 'gray' },
    priority: 'none',
    due_date: '2026-11-05',
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
  }
}

describe('a job on the calendar', () => {
  const today = '2026-11-28' as Day

  it('is closed when done, cancelled or merged, so a past due date is not late', () => {
    for (const category of ['done', 'cancelled', 'merged'] as const) {
      expect(isClosed(job(category)), category).toBe(true)
      expect(isLate(job(category), today), category).toBe(false)
    }
  })

  it('is late when open and past its due day', () => {
    expect(isClosed(job('active'))).toBe(false)
    expect(isLate(job('active'), today)).toBe(true)
  })
})
