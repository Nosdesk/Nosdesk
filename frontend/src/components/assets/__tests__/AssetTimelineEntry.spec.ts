import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { computed } from 'vue'
import { mount, RouterLinkStub } from '@vue/test-utils'
import { FluentBundle, FluentResource } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import type { AssetMove, AssetRecord, AssetRecordType, AssetTimelineEntry } from '@nosdesk/core/types/asset'
import { getDateConfig, setDateConfig } from '@nosdesk/core/utils/dateUtils'
import '@/test/mountWithProviders'

// One timeline entry: a record's facts and cost, the line that says when
// it was written down long after the work, the red of a failed outcome,
// the gutter mark for the state an entry moved the asset into, and a
// disposal said on its status change.

const ticketTitles = vi.hoisted(() => new Map<number, string>())
vi.mock('@/composables/useTicketNumberLookup', () => ({
  numberForTicketId: (id: number) => id + 1000,
  titleForTicketId: (id: number) => ticketTitles.get(id),
}))
vi.mock('@/composables/useUsersDirectory', () => ({
  useUsersDirectory: () => ({
    getUserHandle: (uuid: string) => ({
      user: computed(() => ({ uuid, name: 'Dev Malhotra' })),
      status: computed(() => 'resolved'),
    }),
  }),
}))

import AssetTimelineEntryRow from '../AssetTimelineEntry.vue'

const INSPECTION: AssetRecordType = {
  id: 2,
  slug: 'inspection',
  label: null,
  description: null,
  icon: null,
  color: null,
  field_schema: { type: 'object', properties: {} },
  field_order: [],
  core_fields: {},
  outcomes: [
    { key: 'passed', category: 'done' },
    { key: 'failed', category: 'not_done' },
  ],
  applies_to_kinds: null,
  opens_with_status: null,
  is_builtin: true,
  sort_order: 20,
  archived_at: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  created_by: null,
}

function recordEntry(overrides: Partial<AssetRecord> = {}): AssetTimelineEntry {
  const data = {
    id: 11,
    asset_id: 14,
    record_type_id: 2,
    record_type: 'inspection',
    summary: 'Annual test and tag',
    notes: null,
    occurred_on: '2026-06-09',
    occurred_at: null,
    completed_on: '2026-06-09',
    completed_at: null,
    outcome: 'passed',
    vendor: 'Metro Test and Tag',
    performed_by_uuid: null,
    reference: 'TT-66120',
    cost: { amount: '38.50', currency: 'AUD', amount_minor: 3850 },
    ticket_id: null,
    replacement_asset_id: null,
    holder_uuid: null,
    location: null,
    snapshot_source: 'none',
    attributes: {},
    plugin_fields: {},
    lifecycle_event_id: null,
    schedule_id: null,
    source: 'manual',
    source_ref: null,
    import_job_id: null,
    rule_id: null,
    recorded_at: '2026-06-09T05:00:00Z',
    recorded_by: 'dev',
    updated_at: '2026-06-09T05:00:00Z',
    updated_by: null,
    version: 1,
    files: [],
    ...overrides,
  } as AssetRecord
  return {
    key: `record:${data.id}`,
    source: 'record',
    asset_id: 14,
    day: data.occurred_on,
    at: data.occurred_at,
    recorded_at: data.recorded_at,
    recorded_by: data.recorded_by,
    actor_uuid: data.recorded_by,
    data,
  }
}

const MESSAGES = `
asset-timeline-recorded-fact = recorded { $date }
asset-timeline-imported-fact = imported { $date }
asset-timeline-moved-to = moved to { $status }
asset-timeline-status-moved = Moved to { $status }
asset-timeline-fact = { $label }: { $value }
asset-status-in-repair = In repair
asset-status-disposed = Disposed
asset-disposal-method = Sanitization method
asset-disposal-method-destroy = Destroy
asset-disposal-data-bearing = Data-bearing
asset-lifecycle-timeline-imported = Imported as { $to }
asset-status-in-stock = In stock
asset-timeline-field-change = { $label }: { $before } → { $after }
asset-timeline-field-changed = { $fields } changed
asset-timeline-field-changed-more = { $fields } and { $count } more changed
asset-timeline-field-location = Location
asset-timeline-field-primary_user_uuid = Primary user
asset-timeline-field-purchase_cost = Purchase cost
asset-timeline-field-notes = Notes
asset-timeline-field-name = Name
asset-timeline-field-none = none
asset-timeline-field-removed = Removed
asset-timeline-move-to = Moved to { $place }
asset-timeline-move-nowhere = Place cleared
asset-timeline-move-from-fact = from { $place }
asset-timeline-move-usual-fact = now its usual place
asset-timeline-standin-started = { $standin } standing in
asset-timeline-standin-for = Standing in for { $original }
asset-timeline-standin-ended = Stand-in ended
asset-standin-timeline-left-for-repair = Left for repair. { $standin } standing in
asset-standin-timeline-returned-ended = Returned to { $place }. Stand-in ended
asset-standin-timeline-ended-returned = Stand-in ended. Returned to { $place }
asset-standin-timeline-became-replacement = Became the replacement for { $original }
asset-standin-timeline-replaced-by-standin = Stand-in ended. { $standin } became the replacement
asset-standin-timeline-cancelled = Stand-in cancelled
asset-standin-timeline-route = { $from } → { $to }
asset-timeline-standin-days = { $count ->
    [one] { $count } day
   *[other] { $count } days
}
asset-timeline-someone = someone
`

function render(props: Record<string, unknown>) {
  const bundle = new FluentBundle('en-US', { useIsolating: false })
  bundle.addResource(new FluentResource(MESSAGES))
  return mount(AssetTimelineEntryRow, {
    props,
    global: { plugins: [createFluentVue({ bundles: [bundle] })], stubs: { RouterLink: RouterLinkStub } },
  })
}

const saved = getDateConfig()
beforeEach(() => {
  setDateConfig({ defaultTimezone: 'UTC', defaultLocale: 'en-US' })
  ticketTitles.clear()
})
afterEach(() => setDateConfig(saved))

describe('AssetTimelineEntry', () => {
  it('shows a record with its facts and its cost in its own currency', () => {
    const w = render({ entry: recordEntry(), type: INSPECTION })
    expect(w.text()).toContain('Annual test and tag')
    expect(w.text()).toContain('Metro Test and Tag')
    expect(w.text()).toContain('TT-66120')
    // The code is never dropped: AUD reads A$ in en-US.
    expect(w.text()).toContain('A$38.50')
    expect(w.text()).not.toContain('recorded')
  })

  it('says when a record was written down more than a day after the work', () => {
    const later = render({ entry: recordEntry({ recorded_at: '2026-11-02T03:14:00Z' }), type: INSPECTION })
    expect(later.text()).toContain('recorded Nov 2, 2026')

    const imported = render({
      entry: recordEntry({ recorded_at: '2026-11-02T03:14:00Z', source: 'import' }),
      type: INSPECTION,
    })
    expect(imported.text()).toContain('imported Nov 2, 2026')

    // The next morning is still the same piece of work.
    const nextDay = render({ entry: recordEntry({ recorded_at: '2026-06-10T08:00:00Z' }), type: INSPECTION })
    expect(nextDay.text()).not.toContain('recorded')
  })

  it('paints a failed outcome red and nothing else', () => {
    const w = render({ entry: recordEntry({ outcome: 'failed' }), type: INSPECTION })
    const failed = w.findAll('span').find((s) => s.text() === 'asset-record-outcome-inspection-failed')
    expect(failed?.classes()).toContain('text-status-error')
    const passed = render({ entry: recordEntry(), type: INSPECTION })
    expect(passed.find('.text-status-error').exists()).toBe(false)
  })

  it('puts the state an entry moved the asset into in the gutter', () => {
    const marked = render({ entry: recordEntry({ cost: null }), type: INSPECTION, movedTo: 'in_repair' })
    const mark = marked.get('[role="img"]')
    expect(mark.attributes('aria-label')).toBe('In repair')
    expect(mark.classes()).toContain('text-status-warning')
    // The words stay on the record too.
    expect(marked.text()).toContain('moved to In repair')

    const plain = render({ entry: recordEntry(), type: INSPECTION })
    expect(plain.find('[role="img"]').exists()).toBe(false)
  })

  it('offers Complete on an open record instead of a cost', async () => {
    const w = render({
      entry: recordEntry({ completed_on: null, outcome: null, cost: null }),
      type: INSPECTION,
      canEdit: true,
    })
    expect(w.text()).toContain('asset-timeline-in-progress')
    const complete = w.findAll('button').find((b) => b.text() === 'asset-timeline-complete')
    await complete!.trigger('click')
    expect(w.emitted('complete')).toEqual([[11]])
  })

  it('says a disposal on the status change that made it', () => {
    const entry: AssetTimelineEntry = {
      key: 'status:9',
      source: 'status',
      asset_id: 14,
      day: '2026-09-01',
      at: '2026-09-01T03:30:00Z',
      recorded_at: '2026-09-01T03:30:00Z',
      recorded_by: null,
      actor_uuid: null,
      data: {
        id: 9,
        asset_id: 14,
        from_status: 'retired',
        to_status: 'disposed',
        reason: 'E-waste collection',
        metadata: {},
        occurred_at: '2026-09-01T03:30:00Z',
        disposal: {
          id: 1,
          asset_id: 14,
          lifecycle_event_id: 9,
          sanitization_method: 'destroy',
          data_bearing: true,
          certificate_file_id: null,
          itad_vendor: 'Green Recyclers',
          notes: null,
          actor_uuid: null,
          occurred_at: '2026-09-01T03:30:00Z',
        },
      },
    }
    const w = render({ entry, movedTo: 'disposed' })
    expect(w.text()).toContain('Moved to Disposed')
    expect(w.text()).toContain('Sanitization method: Destroy')
    expect(w.text()).toContain('Data-bearing')
    expect(w.text()).toContain('Green Recyclers')
  })

  it('moves the cost of open work to the facts so Complete keeps the edge', () => {
    const w = render({
      entry: recordEntry({ completed_on: null, outcome: null }),
      type: INSPECTION,
      canEdit: true,
    })
    expect(w.findAll('button').some((b) => b.text() === 'asset-timeline-complete')).toBe(true)
    expect(w.get('p.tl-text').text()).toContain('A$38.50')
  })

  function statusEntry(extra: Record<string, unknown>): AssetTimelineEntry {
    return {
      key: 'status:4',
      source: 'status',
      asset_id: 14,
      day: '2025-08-21',
      at: '2025-08-21T01:00:00Z',
      recorded_at: '2025-08-21T01:00:00Z',
      recorded_by: 'dev',
      actor_uuid: 'dev',
      data: {
        id: 4,
        asset_id: 14,
        from_status: 'in_service',
        to_status: 'in_repair',
        reason: 'No SDI output',
        metadata: {},
        actor_uuid: 'dev',
        ticket_id: 7,
        occurred_at: '2025-08-21T01:00:00Z',
        disposal: null,
        ...extra,
      },
    } as AssetTimelineEntry
  }

  it('names who moved it and links its ticket for staff only', () => {
    const staff = render({ entry: statusEntry({}), canEdit: true })
    expect(staff.text()).toContain('Dev Malhotra')
    const link = staff.findComponent(RouterLinkStub)
    expect(link.props('to')).toBe('/tickets/1007')
    expect(link.text()).toBe('#1007')

    const member = render({ entry: statusEntry({}) })
    expect(member.text()).not.toContain('Dev Malhotra')
    expect(member.findComponent(RouterLinkStub).exists()).toBe(false)
  })

  it("reads the status change's ticket by number and title", () => {
    ticketTitles.set(7, 'Printer jams on tray 2')
    const link = render({ entry: statusEntry({}), canEdit: true }).findComponent(RouterLinkStub)
    expect(link.props('to')).toBe('/tickets/1007')
    expect(link.text()).toBe('#1007 Printer jams on tray 2')
    expect(link.attributes('title')).toBe('#1007 Printer jams on tray 2')
  })

  it("reads a record's linked ticket by number and title", () => {
    const w = render({
      entry: recordEntry({ ticket_id: 7 }),
      type: INSPECTION,
      ticket: { id: 7, number: 1007, title: 'Printer jams on tray 2' },
    })
    const link = w.findAllComponents(RouterLinkStub).find((l) => l.props('to') === '/tickets/1007')
    expect(link?.text()).toBe('#1007 Printer jams on tray 2')

    // The pool's title, which follows a rename, before the timeline's.
    ticketTitles.set(7, 'Fan noise')
    const pooled = render({
      entry: recordEntry({ ticket_id: 7 }),
      type: INSPECTION,
      ticket: { id: 7, number: 1007, title: 'Printer jams on tray 2' },
    })
    expect(pooled.findAllComponents(RouterLinkStub).find((l) => l.props('to') === '/tickets/1007')?.text()).toBe(
      '#1007 Fan noise',
    )
  })

  it('says an import created the asset', () => {
    const w = render({
      entry: statusEntry({ from_status: null, to_status: 'in_stock', metadata: { import_job_id: 'j-1' } }),
      canEdit: true,
    })
    expect(w.text()).toContain('Imported as In stock')
    const marker = render({
      entry: {
        key: 'marker:added:14',
        source: 'marker',
        kind: 'added',
        asset_id: 14,
        day: '2019-03-14',
        at: '2019-03-14T00:00:00Z',
        recorded_at: '2019-03-14T00:00:00Z',
        recorded_by: null,
        actor_uuid: null,
        data: {},
      },
      movedTo: 'in_stock',
      importedTo: 'in_stock',
    })
    expect(marker.text()).toContain('Imported as In stock')
  })

  function fieldEntry(changes: Record<string, unknown>[], names: Record<string, unknown> = {}): AssetTimelineEntry {
    return {
      key: 'field:812',
      source: 'field',
      asset_id: 14,
      day: '2026-03-02',
      at: '2026-03-02T04:00:00Z',
      recorded_at: '2026-03-02T04:00:00Z',
      recorded_by: 'dev',
      actor_uuid: 'dev',
      data: {
        changes,
        names: { users: {}, assets: {}, groups: {}, kinds: {}, ...names },
      },
    } as AssetTimelineEntry
  }

  it('reads a field change as the fields it changed, each before and after', () => {
    const w = render({
      entry: fieldEntry(
        [
          { field: 'location', attribute: false, label: null, format: 'text', before: 'Studio A', after: 'Studio B' },
          {
            field: 'primary_user_uuid',
            attribute: false,
            label: null,
            format: 'user',
            before: null,
            after: 'u-sam',
          },
          {
            field: 'purchase_cost',
            attribute: false,
            label: null,
            format: 'money',
            before: null,
            after: { amount: '1250.50', currency: 'AUD' },
          },
        ],
        { users: { 'u-sam': 'Sam Okafor' } },
      ),
      canEdit: true,
    })
    expect(w.text()).toContain('Location, Primary user, and Purchase cost changed')
    expect(w.text()).toContain('Location: Studio A → Studio B')
    expect(w.text()).toContain('Primary user: none → Sam Okafor')
    // Money keeps its code.
    expect(w.text()).toContain('Purchase cost: none → AUD')
    expect(w.text()).toContain('1,250.50')
    // Who made the change, and no gutter mark: it moved no status.
    expect(w.text()).toContain('Dev Malhotra')
    expect(w.find('[role="img"]').exists()).toBe(false)
  })

  it("names an attribute by its kind's title, else its key, and a gone reference as removed", () => {
    const w = render({
      entry: fieldEntry(
        [
          { field: 'warranty_end', attribute: true, label: 'Warranty end', format: 'date', before: '2025-01-31', after: '2027-01-31' },
          { field: 'dock', attribute: true, label: null, format: 'asset', before: '41', after: '42' },
        ],
        { assets: { '42': { name: 'Dock 42', asset_tag: 'DK-42' } } },
      ),
    })
    expect(w.text()).toContain('Warranty end and dock changed')
    expect(w.text()).toContain('Warranty end: Jan 31, 2025 → Jan 31, 2027')
    expect(w.text()).toContain('dock: Removed → DK-42')
  })

  it('reads a move as where the asset went, from where, and whether it lives there now', () => {
    const place = (label: string) => ({ site_id: 3, location_id: null, label })
    const entry = (to: ReturnType<typeof place> | null, setsHome: boolean): AssetTimelineEntry => ({
      key: 'move:5',
      source: 'move',
      asset_id: 14,
      day: '2026-03-03',
      at: '2026-03-03T01:00:00Z',
      recorded_at: '2026-03-03T01:00:00Z',
      recorded_by: 'dev',
      actor_uuid: 'dev',
      data: {
        id: 5,
        asset_id: 14,
        from: place('Head office › Studio B'),
        to,
        occurred_at: '2026-03-03T01:00:00Z',
        sets_home: setsHome,
        reason: 'repair',
        standin_id: null,
        ticket_id: null,
        record_id: null,
        loan_id: null,
        note: 'Lens fault',
        source: 'transition',
        recorded_at: '2026-03-03T01:00:00Z',
        recorded_by: 'dev',
      },
    })
    const w = render({ entry: entry(place('Workshop'), false) })
    expect(w.text()).toContain('Moved to Workshop')
    expect(w.text()).toContain('from Head office › Studio B')
    expect(w.text()).toContain('Lens fault')
    expect(w.text()).not.toContain('usual place')
    const home = render({ entry: entry(place('Workshop'), true) })
    expect(home.text()).toContain('now its usual place')
    const cleared = render({ entry: entry(null, false) })
    expect(cleared.text()).toContain('Place cleared')
  })

  it('reads a stand-in as the sentence turned to face the asset', () => {
    const entry = (
      kind: 'started' | 'ended',
      role: 'original' | 'standin',
      standin: { id: number; name: string; asset_tag: string | null } | null,
    ): AssetTimelineEntry => ({
      key: `standin:5:${kind}@14`,
      source: 'standin',
      kind,
      asset_id: 14,
      day: kind === 'started' ? '2026-03-03' : '2026-03-17',
      at: kind === 'started' ? '2026-03-03T01:00:00Z' : '2026-03-17T01:00:00Z',
      recorded_at: '2026-03-03T01:00:00Z',
      recorded_by: 'dev',
      actor_uuid: 'dev',
      data: {
        id: 5,
        role,
        original: { id: 14, name: 'Camera 2', asset_tag: 'CAM-002' },
        standin,
        standin_label: standin?.name ?? 'Rental from Videocraft',
        described: standin === null,
        place: { site_id: 3, location_id: 9, label: 'Head office › Studio B' },
        started_at: '2026-03-03T01:00:00Z',
        ended_at: kind === 'ended' ? '2026-03-17T01:00:00Z' : null,
        end_reason: kind === 'ended' ? 'returned' : null,
        days: 14,
        ticket_id: 412,
        record_id: null,
        loan_id: null,
      },
    })
    const loaner = { id: 21, name: 'Loaner camera 4', asset_tag: 'CAM-L04' }
    const started = render({ entry: entry('started', 'original', loaner) })
    expect(started.text()).toContain('Loaner camera 4 standing in')
    expect(started.text()).toContain('Head office › Studio B')
    const facing = render({ entry: entry('started', 'standin', loaner) })
    expect(facing.text()).toContain('Standing in for Camera 2')
    const described = render({ entry: entry('started', 'original', null) })
    expect(described.text()).toContain('Rental from Videocraft standing in')
    const ended = render({ entry: entry('ended', 'standin', loaner) })
    expect(ended.text()).toContain('Stand-in ended')
    expect(ended.text()).toContain('Camera 2')
    expect(ended.text()).toContain('14 days')
    // The ticket it was for, to staff only.
    expect(started.text()).not.toContain('#1412')
    expect(render({ entry: entry('started', 'original', loaner), canEdit: true }).text()).toContain('#1412')
  })

  it('tells the move made with a stand-in on the stand-in row', () => {
    const move = (from: string, to: string, reason: 'repair' | 'standin_end'): AssetMove => ({
      id: 9,
      asset_id: 14,
      from: { site_id: 3, location_id: 9, label: from },
      to: { site_id: 4, location_id: null, label: to },
      occurred_at: '2026-03-03T01:00:00Z',
      sets_home: false,
      reason,
      standin_id: reason === 'repair' ? null : 5,
      ticket_id: 412,
      record_id: null,
      loan_id: null,
      note: null,
      source: 'transition',
      recorded_at: '2026-03-03T01:00:00Z',
      recorded_by: 'dev',
    })
    const span = (kind: 'started' | 'ended', role: 'original' | 'standin', reason: 'returned' | 'became_replacement' = 'returned'): AssetTimelineEntry => ({
      key: `standin:5:${kind}@14`,
      source: 'standin',
      kind,
      asset_id: 14,
      day: '2026-03-03',
      at: '2026-03-03T01:00:00Z',
      recorded_at: '2026-03-03T01:00:00Z',
      recorded_by: 'dev',
      actor_uuid: 'dev',
      data: {
        id: 5,
        role,
        original: { id: 14, name: 'Camera 2', asset_tag: 'CAM-002' },
        standin: { id: 21, name: 'Loaner camera 4', asset_tag: 'CAM-L04' },
        standin_label: 'Loaner camera 4',
        described: false,
        place: { site_id: 3, location_id: 9, label: 'Head office › Studio B' },
        started_at: '2026-03-03T01:00:00Z',
        ended_at: kind === 'ended' ? '2026-03-17T01:00:00Z' : null,
        end_reason: kind === 'ended' ? reason : null,
        days: 14,
        ticket_id: 412,
        record_id: null,
        loan_id: null,
      },
    })
    const left = render({
      entry: span('started', 'original'),
      placeMove: move('Head office › Studio B', 'Workshop › Bench', 'repair'),
    })
    expect(left.text()).toContain('Left for repair. Loaner camera 4 standing in')
    expect(left.text()).toContain('Studio B → Workshop › Bench')

    const back = render({
      entry: span('ended', 'original'),
      placeMove: move('Workshop › Bench', 'Head office › Studio B', 'standin_end'),
    })
    expect(back.text()).toContain('Returned to Studio B. Stand-in ended')
    expect(back.text()).toContain('Loaner camera 4')

    const home = render({
      entry: span('ended', 'standin'),
      placeMove: move('Head office › Studio B', 'Workshop › Loan shelf', 'standin_end'),
    })
    expect(home.text()).toContain('Stand-in ended. Returned to Loan shelf')

    expect(render({ entry: span('ended', 'standin', 'became_replacement') }).text()).toContain(
      'Became the replacement for Camera 2',
    )
  })

  it('counts past three fields in its title', () => {
    const change = (field: string) => ({ field, attribute: false, label: null, format: 'text', before: 'a', after: 'b' })
    const w = render({ entry: fieldEntry(['name', 'location', 'notes', 'model'].map(change)) })
    expect(w.text()).toContain('Name, Location and 2 more changed')
  })
})
