import { describe, expect, it, vi } from 'vitest'
import type { CardData } from '@nosdesk/core/sync/views/types'
import { mountWithProviders } from '@/test/mountWithProviders'

// A job with a place says where in its reference details. The next job of
// today alone has a third line: its street and the way to the maps app.

const platform = vi.hoisted(() => ({ openExternalUrl: vi.fn() }))
vi.mock('@/platform', () => platform)
vi.mock('@/composables/useUsersDirectory', async () => {
  const { computed } = await import('vue')
  return { useUsersDirectory: () => ({ getUserHandle: () => ({ user: computed(() => ({ name: 'Priya Raman' })) }) }) }
})

import AgendaRow from '../AgendaRow.vue'
import DayJobRow from '../../calendar/DayJobRow.vue'

const TODAY = '2026-12-02'

function job(extra: Partial<CardData> = {}): CardData {
  return {
    id: 412,
    number: 412,
    title: 'Leaking tap in the laundry',
    workflow_state: { id: 2, name: 'Open', category: 'backlog', color: 'gray' },
    priority: 'none',
    requester_uuid: 'u-1',
    due_date: null,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    last_activity_at: '2026-11-01T00:00:00Z',
    ...extra,
  } as CardData
}

const MAPS = 'https://www.google.com/maps/search/?api=1&query=-37.856100,144.992100'

describe('AgendaRow', () => {
  it('says the town between the number and the requester', () => {
    const wrapper = mountWithProviders(AgendaRow, { card: job(), today: TODAY, place: 'Windsor' })
    const details = wrapper.get('[data-row-place]').element.parentElement!
    const words = Array.from(details.children).map((el) => el.textContent?.trim())
    expect(words).toEqual(['#412', 'Windsor', 'Priya Raman'])
    expect(wrapper.find('[data-row-next]').exists()).toBe(false)
  })

  it('shows no place for a job without one', () => {
    const wrapper = mountWithProviders(AgendaRow, { card: job(), today: TODAY })
    expect(wrapper.find('[data-row-place]').exists()).toBe(false)
  })

  it('gives the next job its street and Open in Maps on a line of their own', async () => {
    const wrapper = mountWithProviders(AgendaRow, {
      card: job(),
      today: TODAY,
      place: 'Windsor',
      next: { street: '27 Earl St', maps: MAPS },
    })
    const next = wrapper.get('[data-row-next]')
    expect(next.text()).toContain('27 Earl St')
    const maps = next.get('[data-row-maps]')
    expect(maps.attributes('href')).toBe(MAPS)
    await maps.trigger('click')
    expect(platform.openExternalUrl).toHaveBeenCalledWith(MAPS)
    // The control keeps its press: the row neither opens nor drags.
    expect(wrapper.emitted('open')).toBeUndefined()
    await maps.trigger('pointerdown')
    expect(wrapper.emitted('row-down')).toBeUndefined()
  })

  it('has no third line when the parent passes none (no street, or no link)', () => {
    const wrapper = mountWithProviders(AgendaRow, { card: job(), today: TODAY, place: 'Head office', next: null })
    expect(wrapper.find('[data-row-next]').exists()).toBe(false)
    expect(wrapper.find('[data-row-maps]').exists()).toBe(false)
  })
})

describe('DayJobRow', () => {
  it('says the town between the number and the requester', () => {
    const wrapper = mountWithProviders(DayJobRow, { card: job(), today: TODAY, locale: 'en-AU', gutter: false, place: 'Windsor' })
    const details = wrapper.get('[data-row-place]').element.parentElement!
    const words = Array.from(details.children).map((el) => el.textContent?.trim())
    expect(words).toEqual(['#412', 'Windsor', 'Priya Raman'])
  })

  it('shows no place for a job without one', () => {
    const wrapper = mountWithProviders(DayJobRow, { card: job(), today: TODAY, locale: 'en-AU', gutter: false })
    expect(wrapper.find('[data-row-place]').exists()).toBe(false)
  })
})
