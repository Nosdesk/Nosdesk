/**
 * The three SLA surfaces that once ignored whether the workspace has SLA:
 * the SLA group-by (the menu and the grouping in effect), the calendar's
 * SLA target dates, and the SLA health widget (drawn and offered). Each
 * follows `slaEnabled`, which the server derives from SLA's state and its
 * policies. A stored choice survives SLA being off and comes back with it.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { computed, effectScope, nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { FluentBundle, FluentResource } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import enUS from '../../../../i18n/locales/en-US/main.ftl?raw'
import type { CardData } from '@nosdesk/core/sync/views/types'
import {
  applyWorkspaceCapabilities,
  resetWorkspaceCapabilities,
} from '@/composables/useWorkspaceCapabilities'
import { isTicketGroupAvailable, useTicketsGrouping } from '@/composables/useTicketsGrouping'
import { slaCalendarOverlays } from '@/sync/views/calendar/slaOverlays'

vi.mock('@/composables/useUsersDirectory', () => ({
  useUsersDirectory: () => ({ getUser: () => computed(() => undefined) }),
}))

const NOW = Date.parse('2026-11-30T09:00:00Z')

function card(id: number, targetAt: string, breached = false): CardData {
  return {
    id,
    number: id,
    title: `Ticket ${id}`,
    workflow_state: { id: 1, name: 'Open', category: 'started', color: null },
    sla: {
      target_at: targetAt,
      start_at: '2026-11-30T08:00:00Z',
      breached,
      paused: false,
      pill_color: breached ? 'red' : 'green',
      seconds_remaining: 3600,
      met_at: null,
    },
  } as unknown as CardData
}

beforeEach(() => {
  localStorage.clear()
  resetWorkspaceCapabilities()
})
afterEach(() => resetWorkspaceCapabilities())

describe('SLA group-by', () => {
  it('is offered only while the workspace has SLA', () => {
    expect(isTicketGroupAvailable('sla', false)).toBe(false)
    expect(isTicketGroupAvailable('sla', true)).toBe(true)
    expect(isTicketGroupAvailable('status', false)).toBe(true)
  })

  it('reads a stored SLA grouping as the default while SLA is off, and keeps it', async () => {
    applyWorkspaceCapabilities({ sla_enabled: true })
    const scope = effectScope()
    await scope.run(async () => {
      const grouping = useTicketsGrouping(() => 'all', () => 'none')
      grouping.setGroupBy('sla')
      expect(grouping.groupBy.value).toBe('sla')

      applyWorkspaceCapabilities({ sla_enabled: false })
      await nextTick()
      expect(grouping.groupBy.value).toBe('none')
      const buckets = grouping.buckets(computed(() => [card(1, '2026-11-30T12:00:00Z')]))
      expect(buckets.value).toEqual([])
      expect(localStorage.getItem('tickets-group-by:all')).toBe('sla')

      applyWorkspaceCapabilities({ sla_enabled: true })
      await nextTick()
      expect(grouping.groupBy.value).toBe('sla')
    })
    scope.stop()
  })

  it('leaves SLA out of the grouping menu while SLA is off', async () => {
    const { default: Controls } = await import('@/components/views/TicketsSortGroupControls.vue')
    const bundle = new FluentBundle('en-US', { useIsolating: false })
    bundle.addResource(new FluentResource(enUS))
    const render = () =>
      mount(Controls, {
        props: { sortField: 'updated_at', sortDir: 'desc', groupBy: 'none' },
        global: { plugins: [createFluentVue({ bundles: [bundle] })] },
      })
    const slaLabel = bundle.formatPattern(bundle.getMessage('views-display-menu-group-sla')!.value!)
    const labels = (w: ReturnType<typeof render>) => w.findAll('button').map((b) => b.text())

    applyWorkspaceCapabilities({ sla_enabled: false })
    expect(labels(render())).not.toContain(slaLabel)
    applyWorkspaceCapabilities({ sla_enabled: true })
    expect(labels(render())).toContain(slaLabel)
  })
})

describe('calendar SLA dates', () => {
  const opts = (slaEnabled: boolean) => ({
    slaEnabled,
    now: NOW,
    timezone: 'UTC',
    label: (fell: boolean, c: CardData) => `${fell ? 'fell' : 'due'}:${c.id}`,
    href: (c: CardData) => `/tickets/${c.id}`,
  })

  it('marks no date while the workspace has no SLA, whatever pills cards hold', () => {
    const cards = [card(1, '2026-12-01T12:00:00Z'), card(2, '2026-11-29T12:00:00Z', true)]
    expect(slaCalendarOverlays(cards, opts(false))).toEqual([])
    const marked = slaCalendarOverlays(cards, opts(true))
    expect(marked.map((o) => [o.date, o.label])).toEqual([
      ['2026-12-01', 'due:1'],
      ['2026-11-29', 'fell:2'],
    ])
  })
})

describe('SLA health widget', () => {
  it('is drawn and offered only while the workspace has SLA', async () => {
    const { WIDGET_REGISTRY, widgetById, widgetInPlay, defaultLayoutFor, mergeWithRegistry } =
      await import('@/views/dashboard/widgets')
    const def = widgetById('sla-health')
    expect(def?.requires).toBe('sla')
    expect(widgetInPlay(def!, { slaEnabled: false })).toBe(false)
    expect(widgetInPlay(def!, { slaEnabled: true })).toBe(true)
    // Every other widget is unaffected.
    expect(
      WIDGET_REGISTRY.filter((w) => w.id !== 'sla-health').every((w) =>
        widgetInPlay(w, { slaEnabled: false }),
      ),
    ).toBe(true)
    // The layout keeps it, so it comes back where it was.
    const layout = mergeWithRegistry(defaultLayoutFor('admin'), 'admin')
    expect(layout.widgets.find((w) => w.id === 'sla-health')?.visible).toBe(true)
  })
})
