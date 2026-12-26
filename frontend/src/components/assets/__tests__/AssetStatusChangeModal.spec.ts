import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { FluentBundle, FluentResource } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import { createPinia } from 'pinia'
import { PiniaColada } from '@pinia/colada'
import type {
  AssetRecord,
  AssetRecordCatalogueEntry,
  AssetRecordType,
} from '@nosdesk/core/types/asset'
import '@/test/mountWithProviders'
import { formatDate, getDateConfig, setDateConfig } from '@nosdesk/core/utils/dateUtils'

// The status dialog opens a record when an asset goes into a status a record
// type opens with (ticked by default, the type added from the catalogue the
// first time), and completes the open record when it comes out, asking
// which one when there are several. Save waits for what it needs to know.

const lifecycle = vi.hoisted(() => ({ transition: vi.fn(), listItadVendors: vi.fn() }))
const records = vi.hoisted(() => ({ types: vi.fn(), catalogue: vi.fn(), list: vi.fn() }))
const statuses = vi.hoisted(() => ({ list: vi.fn() }))
const places = vi.hoisted(() => ({ whereabouts: vi.fn() }))
const assets = vi.hoisted(() => ({ getPaginatedAssets: vi.fn() }))

vi.mock('@nosdesk/core/services/assetLifecycleService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetLifecycleService')>()),
  assetLifecycleService: lifecycle,
}))
vi.mock('@nosdesk/core/services/assetRecordService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetRecordService')>()),
  assetRecordService: records,
}))
vi.mock('@nosdesk/core/services/assetStatusService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetStatusService')>()),
  assetStatusService: statuses,
}))
vi.mock('@nosdesk/core/services/assetPlaceService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetPlaceService')>()),
  assetPlaceService: places,
}))
vi.mock('@/services/assetService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/assetService')>()),
  getPaginatedAssets: assets.getPaginatedAssets,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))

import AssetStatusChangeModal from '../AssetStatusChangeModal.vue'

// Plain stand-ins for the controls, so the spec drives them directly.
const stubs = {
  Modal: defineComponent({
    props: { show: Boolean },
    setup: (_, { slots }) => () => h('div', [slots.default?.(), slots.footer?.()]),
  }),
  BaseDropdown: defineComponent({
    props: { modelValue: [String, Number], options: Array, label: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h(
        'select',
        {
          'data-label': props.label,
          value: props.modelValue,
          onChange: (e: Event) => emit('update:modelValue', (e.target as HTMLSelectElement).value),
        },
        (props.options as { value: string | number; label: string }[]).map((o) =>
          h('option', { value: o.value }, o.label),
        ),
      ),
  }),
  Checkbox: defineComponent({
    props: { modelValue: Boolean, label: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('input', {
        type: 'checkbox',
        'data-label': props.label,
        checked: props.modelValue,
        onChange: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).checked),
      }),
  }),
  DatePicker: defineComponent({
    props: { modelValue: String, label: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('input', {
        type: 'date',
        'data-label': props.label,
        value: props.modelValue,
        onInput: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).value),
      }),
  }),
  FormInput: defineComponent({
    props: { modelValue: String, label: String, error: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('label', [
        h('input', {
          'data-label': props.label,
          value: props.modelValue,
          onInput: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).value),
        }),
        props.error ? h('span', { 'data-error': props.label }, props.error) : null,
      ]),
  }),
  Autocomplete: true,
  FormTextarea: true,
  // The field hands back the workshop bench on a click, as the picker would.
  PlaceField: defineComponent({
    props: { modelValue: Object, label: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('button', {
        'data-place-field': props.label,
        onClick: () =>
          emit('update:modelValue', { kind: 'site', siteId: 2, locationId: 20, label: 'Workshop › Bench' }),
      }),
  }),
}

const REPAIR_FIELDS = {
  field_schema: {
    type: 'object',
    properties: {
      fault: { type: 'string' },
      offsite: { type: 'boolean' },
      expected_return: { type: 'string', format: 'date' },
    },
  },
  field_order: ['fault', 'offsite', 'expected_return'],
  core_fields: {},
  outcomes: [
    { key: 'repaired', category: 'done' as const },
    { key: 'beyond_repair', category: 'not_done' as const },
  ],
}

const REPAIR_ENTRY: AssetRecordCatalogueEntry = {
  slug: 'repair',
  icon: 'settings',
  sort_order: 10,
  opens_with_status: 'in_repair',
  ...REPAIR_FIELDS,
  added: false,
  type: null,
}

function repairType(overrides: Partial<AssetRecordType> = {}): AssetRecordType {
  return {
    id: 3,
    slug: 'repair',
    label: null,
    description: null,
    icon: 'settings',
    color: null,
    ...REPAIR_FIELDS,
    applies_to_kinds: null,
    opens_with_status: 'in_repair',
    is_builtin: true,
    sort_order: 10,
    archived_at: null,
    created_at: '2026-11-01T00:00:00Z',
    updated_at: '2026-11-01T00:00:00Z',
    created_by: null,
    ...overrides,
  }
}

function openRecord(id: number, reference: string | null, recordTypeId = 3): AssetRecord {
  return {
    id,
    asset_id: 7,
    record_type_id: recordTypeId,
    record_type: 'repair',
    summary: null,
    notes: null,
    occurred_on: '2026-11-0' + id,
    occurred_at: null,
    completed_on: null,
    completed_at: null,
    outcome: null,
    vendor: null,
    performed_by_uuid: null,
    reference,
    cost: null,
    ticket_id: null,
    replacement_asset_id: null,
    holder_uuid: null,
    location: null,
    snapshot_source: 'none',
    attributes: {},
    plugin_fields: {},
    lifecycle_event_id: null,
    schedule_id: null,
    source: 'transition',
    source_ref: null,
    import_job_id: null,
    rule_id: null,
    recorded_at: '2026-11-01T00:00:00Z',
    recorded_by: null,
    updated_at: '2026-11-01T00:00:00Z',
    updated_by: null,
    version: 1,
    files: [],
  }
}

let wrapper: VueWrapper | null = null

/** Mount the dialog; messages resolve to their ids unless `messages` gives
 *  them text. */
async function open(
  props: { currentStatus: string; assetKind?: string; assetName?: string },
  messages = '',
): Promise<VueWrapper> {
  const bundle = new FluentBundle('en-US', { useIsolating: false })
  if (messages) bundle.addResource(new FluentResource(messages))
  wrapper = mount(AssetStatusChangeModal, {
    props: { show: true, assetId: 7, hasActiveLoan: false, ...props },
    global: {
      plugins: [
        createFluentVue({ bundles: [bundle] }),
        createPinia(),
        [PiniaColada, {}] as never,
      ],
      stubs,
    },
  })
  await flushPromises()
  return wrapper
}

const byLabel = (w: VueWrapper, label: string) => w.get(`[data-label="${label}"]`)

async function choose(w: VueWrapper, label: string, value: string) {
  await byLabel(w, label).setValue(value)
  await flushPromises()
}

const saveButton = (w: VueWrapper) =>
  w.findAll('button').find((b) => b.text().includes('asset-lifecycle-modal-submit'))!

async function submit(w: VueWrapper) {
  const save = w.findAll('button').find((b) => b.text().includes('asset-lifecycle-modal-submit'))
  await save!.trigger('click')
  await flushPromises()
}

const sent = () => lifecycle.transition.mock.calls[0]?.[1]

beforeEach(() => {
  lifecycle.transition.mockResolvedValue({ id: 1 })
  lifecycle.listItadVendors.mockResolvedValue([])
  records.types.mockResolvedValue({ types: [], currency: 'AUD', suggested_currency: 'AUD' })
  records.catalogue.mockResolvedValue([REPAIR_ENTRY])
  records.list.mockResolvedValue({ records: [], next_cursor: null })
  // A server without the statuses endpoint, unless a case says otherwise.
  statuses.list.mockResolvedValue(null)
  // No place and no stand-in, unless a case says otherwise.
  places.whereabouts.mockResolvedValue(null)
  assets.getPaginatedAssets.mockResolvedValue({ data: [] })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.clearAllMocks()
})

describe('AssetStatusChangeModal', () => {
  it('opens a repair record, ticked, with the repair fields, even before the type is added', async () => {
    const w = await open({ currentStatus: 'in_service' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')

    const section = w.get('[data-testid="open-record"]')
    const tick = byLabel(w, 'asset-lifecycle-record-open')
    expect((tick.element as HTMLInputElement).checked).toBe(true)
    // The type's fields, titled from the catalogue, in their order.
    expect(section.text()).toMatch(
      /asset-record-field-repair-fault[\s\S]*asset-record-field-repair-offsite[\s\S]*asset-record-field-repair-expected_return/,
    )
    // The old repair inputs give way to the record's.
    expect(w.find('[data-label="asset-lifecycle-meta-rma"]').exists()).toBe(false)

    await byLabel(w, 'asset-lifecycle-record-vendor').setValue(' Camera Clinic ')
    await byLabel(w, 'asset-lifecycle-record-reference').setValue('RMA-4471')
    await submit(w)

    expect(sent()).toMatchObject({
      to_status: 'in_repair',
      metadata: {},
      record: { vendor: 'Camera Clinic', reference: 'RMA-4471', summary: null, attributes: {} },
    })
    expect(sent().complete_record).toBeUndefined()
  })

  it('opens none when unticked', async () => {
    const w = await open({ currentStatus: 'in_service' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    await byLabel(w, 'asset-lifecycle-record-open').setValue(false)
    await submit(w)
    expect(sent().record).toBeUndefined()
  })

  it('keeps the old repair details when no type is offered for the asset', async () => {
    records.types.mockResolvedValue({
      types: [repairType({ applies_to_kinds: ['vehicle'] })],
      currency: 'AUD',
      suggested_currency: 'AUD',
    })
    records.catalogue.mockResolvedValue([{ ...REPAIR_ENTRY, added: true }])
    const w = await open({ currentStatus: 'in_service', assetKind: 'device' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    expect(w.find('[data-testid="open-record"]').exists()).toBe(false)
    await byLabel(w, 'asset-lifecycle-meta-rma').setValue('RMA-9')
    await submit(w)
    expect(sent()).toMatchObject({ metadata: { rma_number: 'RMA-9' } })
    expect(sent().record).toBeUndefined()
  })

  it('completes the open record when the asset leaves repair', async () => {
    records.types.mockResolvedValue({
      types: [repairType()],
      currency: 'AUD',
      suggested_currency: 'AUD',
    })
    records.list.mockResolvedValue({ records: [openRecord(5, 'RMA-1')], next_cursor: null })
    const w = await open({ currentStatus: 'in_repair' })
    expect(records.list).toHaveBeenCalledWith(7, { open: true, leaving: 'in_repair' })

    expect(w.find('[data-testid="complete-record"]').exists()).toBe(true)
    expect(w.find('[data-label="asset-lifecycle-record-which"]').exists()).toBe(false)
    await choose(w, 'asset-lifecycle-record-outcome', 'repaired')
    await byLabel(w, 'asset-lifecycle-record-cost').setValue('1,250.50')
    await byLabel(w, 'asset-lifecycle-record-completed-on').setValue('2026-11-20')
    await submit(w)

    expect(sent().complete_record).toEqual({
      record_id: 5,
      outcome: 'repaired',
      cost: { amount: '1250.50', currency: 'AUD' },
      completed_on: '2026-11-20',
    })
    expect(sent().record).toBeUndefined()
  })

  it('asks which record to complete when several are open', async () => {
    records.types.mockResolvedValue({
      types: [repairType()],
      currency: 'AUD',
      suggested_currency: 'AUD',
    })
    records.list.mockResolvedValue({
      records: [openRecord(5, 'RMA-1'), openRecord(6, null)],
      next_cursor: null,
    })
    const w = await open({ currentStatus: 'in_repair' })
    const which = byLabel(w, 'asset-lifecycle-record-which')
    expect(which.findAll('option')).toHaveLength(2)

    await submit(w)
    expect(lifecycle.transition).not.toHaveBeenCalled()

    await choose(w, 'asset-lifecycle-record-which', '6')
    await submit(w)
    // Left on today, the record completes at the move.
    expect(sent().complete_record).toEqual({
      record_id: 6,
      outcome: null,
      cost: null,
      completed_on: null,
    })
  })
})

describe('AssetStatusChangeModal guards', () => {
  it('reads the cost in the reader\'s locale and refuses what it cannot read', async () => {
    records.types.mockResolvedValue({
      types: [repairType()],
      currency: 'USD',
      suggested_currency: 'USD',
    })
    records.list.mockResolvedValue({ records: [openRecord(5, 'RMA-1')], next_cursor: null })
    const w = await open({ currentStatus: 'in_repair' })

    // "1,250" in en-US is a thousand and more, never 1.25.
    await byLabel(w, 'asset-lifecycle-record-cost').setValue('1,250')
    await submit(w)
    expect(sent().complete_record.cost).toEqual({ amount: '1250', currency: 'USD' })

    lifecycle.transition.mockClear()
    await byLabel(w, 'asset-lifecycle-record-cost').setValue('12,50')
    await flushPromises()
    expect(w.get('[data-error="asset-lifecycle-record-cost"]').text()).toBe(
      'asset-lifecycle-record-cost-invalid',
    )
    expect(saveButton(w).attributes('disabled')).toBeDefined()
    await submit(w)
    expect(lifecycle.transition).not.toHaveBeenCalled()
  })

  it('reads cost decimals with a comma for a French reader', async () => {
    const before = getDateConfig()
    setDateConfig({ defaultLocale: 'fr-FR' })
    try {
      records.types.mockResolvedValue({
        types: [repairType()],
        currency: 'EUR',
        suggested_currency: 'EUR',
      })
      records.list.mockResolvedValue({ records: [openRecord(5, 'RMA-1')], next_cursor: null })
      const w = await open({ currentStatus: 'in_repair' })
      await byLabel(w, 'asset-lifecycle-record-cost').setValue('12,50')
      await submit(w)
      expect(sent().complete_record.cost).toEqual({ amount: '12.50', currency: 'EUR' })
    } finally {
      setDateConfig(before)
    }
  })

  it('shows a record\'s opening day as that day west of UTC', async () => {
    const before = getDateConfig()
    setDateConfig({ defaultTimezone: 'America/Los_Angeles' })
    try {
      records.types.mockResolvedValue({
        types: [repairType()],
        currency: 'AUD',
        suggested_currency: 'AUD',
      })
      records.list.mockResolvedValue({
        records: [openRecord(5, 'RMA-1'), openRecord(6, null)],
        next_cursor: null,
      })
      const w = await open(
        { currentStatus: 'in_repair' },
        'asset-lifecycle-record-choice = Opened { $date } ({ $detail })\n' +
          'asset-lifecycle-record-choice-plain = Opened { $date }\n',
      )
      const labels = byLabel(w, 'asset-lifecycle-record-which')
        .findAll('option')
        .map((o) => o.text())
      const fifth = formatDate('2026-11-05', 'date', 'UTC')
      // Read in Los Angeles, the bare day would be the 4th.
      expect(formatDate('2026-11-05', 'date')).not.toBe(fifth)
      expect(labels).toEqual([
        `Opened ${fifth} (RMA-1)`,
        `Opened ${formatDate('2026-11-06', 'date', 'UTC')}`,
      ])
    } finally {
      setDateConfig(before)
    }
  })

  it('completes a record a move into the status opened, whatever its type', async () => {
    // Calibration now opens with in_repair; the open repair predates it.
    records.types.mockResolvedValue({
      types: [
        repairType({ opens_with_status: null }),
        repairType({ id: 9, slug: 'calibration', label: 'Calibration', is_builtin: false }),
      ],
      currency: 'AUD',
      suggested_currency: 'AUD',
    })
    records.list.mockResolvedValue({ records: [openRecord(5, 'RMA-1', 3)], next_cursor: null })
    const w = await open({ currentStatus: 'in_repair' })
    expect(w.find('[data-testid="complete-record"]').exists()).toBe(true)
    expect(byLabel(w, 'asset-lifecycle-record-complete').exists()).toBe(true)
    await choose(w, 'asset-lifecycle-record-outcome', 'repaired')
    await submit(w)
    expect(sent().complete_record).toMatchObject({ record_id: 5, outcome: 'repaired' })
  })

  it('keeps Save off until the types and open records have loaded', async () => {
    let release: (value: unknown) => void = () => {}
    records.list.mockReturnValue(new Promise((resolve) => (release = resolve)))
    records.types.mockResolvedValue({
      types: [repairType()],
      currency: 'AUD',
      suggested_currency: 'AUD',
    })
    const w = await open({ currentStatus: 'in_repair' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_service')
    expect(saveButton(w).attributes('disabled')).toBeDefined()
    await submit(w)
    expect(lifecycle.transition).not.toHaveBeenCalled()

    release({ records: [openRecord(5, 'RMA-1')], next_cursor: null })
    await flushPromises()
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
    await submit(w)
    expect(sent().complete_record).toMatchObject({ record_id: 5 })
  })
})

describe('AssetStatusChangeModal targets', () => {
  const options = (w: VueWrapper) =>
    byLabel(w, 'asset-lifecycle-modal-to-status')
      .findAll('option')
      .map((o) => o.attributes('value'))

  const category = (key: string, targets: { key: string; needs: string[] }[]) => ({
    key,
    default: key === 'in_service',
    start: true,
    loanable: false,
    assignable: false,
    old_asset_target: false,
    terminal: false,
    targets,
  })

  it('offers the moves the server allows, and what each needs', async () => {
    statuses.list.mockResolvedValue({
      categories: [
        category('in_stock', [
          { key: 'in_service', needs: [] },
          { key: 'on_loan', needs: ['active_loan'] },
          { key: 'retired', needs: [] },
          { key: 'disposed', needs: ['disposal'] },
        ]),
      ],
      statuses: [],
    })
    const w = await open({ currentStatus: 'in_stock' })
    expect(options(w)).toEqual(['in_service', 'retired', 'disposed'])
    expect(options(w)).not.toContain('on_order')
  })

  it('offers on loan back only while a loan is open', async () => {
    statuses.list.mockResolvedValue({
      categories: [
        category('in_service', [
          { key: 'in_stock', needs: [] },
          { key: 'on_loan', needs: ['active_loan'] },
        ]),
      ],
      statuses: [],
    })
    wrapper = mount(AssetStatusChangeModal, {
      props: { show: true, assetId: 7, hasActiveLoan: true, currentStatus: 'in_service' },
      global: {
        plugins: [
          createFluentVue({ bundles: [new FluentBundle('en-US', { useIsolating: false })] }),
          createPinia(),
          [PiniaColada, {}] as never,
        ],
        stubs,
      },
    })
    await flushPromises()
    expect(options(wrapper)).toEqual(['in_stock', 'on_loan'])
  })

  it('offers every other status, as before, when the server answers 404', async () => {
    statuses.list.mockResolvedValue(null)
    const w = await open({ currentStatus: 'in_stock' })
    expect(options(w)).toEqual([
      'in_service',
      'on_order',
      'in_transit',
      'in_repair',
      'retired',
      'lost',
      'disposed',
    ])
  })

  // ---- Where it goes, and what stands in (location 1.2, P10) ---------------

  const STUDIO_B = { site_id: 1, location_id: 13, label: 'Head office › Studio B' }
  const BENCH = { site_id: 2, location_id: 20, label: 'Workshop › Bench' }
  const LOANER = { id: 21, name: 'Loaner camera 4', asset_tag: 'CAM-L04', status: 'in_stock' }
  const SPARE = { id: 22, name: 'Camera 9', asset_tag: 'CAM-009', status: 'in_service' }

  function liveStandin(described = false) {
    return {
      id: 5,
      role: 'original',
      original: { id: 7, name: 'Camera 2' },
      standin: described ? null : { id: 21, name: 'Loaner camera 4' },
      standin_label: described ? 'Rental from Videocraft' : 'Loaner camera 4',
      described,
      place: STUDIO_B,
      started_at: '2026-03-03T01:00:00Z',
      ended_at: null,
      end_reason: null,
      days: 3,
      ticket_id: null,
      record_id: null,
      loan_id: null,
    }
  }

  async function chooseStandin(w: VueWrapper, name: string) {
    await w.get('[data-testid="standin-find"]').trigger('focus')
    await flushPromises()
    const option = w.findAll('[data-testid="standin-option"]').find((o) => o.text().includes(name))
    await option!.trigger('click')
    await flushPromises()
  }

  it('adds nothing about places to a move into repair when the rows are left empty', async () => {
    places.whereabouts.mockResolvedValue({ asset_id: 7, current: STUDIO_B, usual: STUDIO_B, away: false, since: null, moves: [], standin: null })
    const w = await open({ currentStatus: 'in_service', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    expect(w.find('[data-testid="standin-start"]').exists()).toBe(true)
    // Nothing is listed until someone asks for an asset.
    expect(assets.getPaginatedAssets).not.toHaveBeenCalled()
    await submit(w)
    const body = sent()
    for (const key of ['move_to', 'standin', 'return_to_usual', 'end_standin']) expect(body).not.toHaveProperty(key)
  })

  it('offers the place and stand-in rows only for a move that sends the asset away', async () => {
    const w = await open({ currentStatus: 'in_service' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_stock')
    expect(w.find('[data-testid="standin-start"]').exists()).toBe(false)
    expect(w.find('[data-testid="standin-return"]').exists()).toBe(false)
  })

  it('sends where it is going and the asset standing in, which goes where the original is now', async () => {
    // Away from its usual place already: the stand-in covers where it is, not where it lives.
    places.whereabouts.mockResolvedValue({ asset_id: 7, current: STUDIO_B, usual: BENCH, away: true, since: null, moves: [], standin: null })
    assets.getPaginatedAssets.mockResolvedValue({ data: [SPARE, { id: 7, name: 'Camera 2', status: 'in_service' }, LOANER] })
    const w = await open({ currentStatus: 'in_service', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')

    await w.get('[data-place-field="asset-standin-where-going"]').trigger('click')
    await w.get('[data-testid="standin-find"]').trigger('focus')
    await flushPromises()
    // Spares in stock first, and never the asset itself.
    expect(w.findAll('[data-testid="standin-option"]').map((o) => o.text())).toEqual([
      expect.stringContaining('Loaner camera 4'),
      expect.stringContaining('Camera 9'),
    ])
    expect(assets.getPaginatedAssets.mock.calls[0][0]).toMatchObject({ status: 'in_stock,in_service' })
    await chooseStandin(w, 'Loaner camera 4')

    expect(w.get('[data-testid="standin-chosen"]').text()).toContain('CAM-L04')
    expect(w.get('[data-testid="standin-goes-to"]').text()).toBe('asset-standin-goes-to')
    // Status ticked; holder and groups not.
    expect((byLabel(w, 'asset-standin-set-status').element as HTMLInputElement).checked).toBe(true)
    expect((byLabel(w, 'asset-standin-copy-assignment').element as HTMLInputElement).checked).toBe(false)

    await submit(w)
    const body = sent()
    expect(body.move_to).toEqual({ site_id: 2, location_id: 20 })
    // Ticked is the server's default, so only the asset is named.
    expect(body.standin).toEqual({ asset_id: 21 })
    expect(body).not.toHaveProperty('return_to_usual')
    expect(body).not.toHaveProperty('end_standin')
  })

  it('says the ticks it was given: status left as it is, holder and groups copied', async () => {
    assets.getPaginatedAssets.mockResolvedValue({ data: [LOANER, SPARE] })
    const w = await open({ currentStatus: 'in_service', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    await chooseStandin(w, 'Loaner camera 4')
    await byLabel(w, 'asset-standin-set-status').setValue(false)
    await byLabel(w, 'asset-standin-copy-assignment').setValue(true)
    await submit(w)
    expect(sent().standin).toEqual({ asset_id: 21, set_status: false, copy_assignment: true })
    expect(sent()).not.toHaveProperty('move_to')
  })

  it('has no status tick for a stand-in already in service', async () => {
    assets.getPaginatedAssets.mockResolvedValue({ data: [SPARE] })
    const w = await open({ currentStatus: 'in_service' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    await chooseStandin(w, 'Camera 9')
    expect(w.find('[data-label="asset-standin-set-status"]').exists()).toBe(false)
    await submit(w)
    expect(sent().standin).toEqual({ asset_id: 22 })
  })

  it('takes a stand-in that is not an asset here as one described line', async () => {
    const w = await open({ currentStatus: 'in_service', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    await w.get('[data-testid="standin-mode"]').trigger('click')
    expect(w.get('[data-testid="standin-mode"]').text()).toBe('asset-standin-choose-instead')
    // An empty line is no stand-in.
    await w.get('[data-testid="standin-describe"] input').setValue('  Rental from Videocraft, serial 88214 ')
    // It is not an asset: no status, no holder to give it.
    expect(w.find('[data-label="asset-standin-copy-assignment"]').exists()).toBe(false)
    await submit(w)
    expect(sent().standin).toEqual({ description: 'Rental from Videocraft, serial 88214' })
  })

  it('offers, ticked, to return the asset to its usual place and end the stand-in', async () => {
    places.whereabouts.mockImplementation(async (id: number) =>
      id === 7
        ? { asset_id: 7, current: BENCH, usual: STUDIO_B, away: true, since: null, moves: [], standin: liveStandin() }
        : { asset_id: 21, current: STUDIO_B, usual: { site_id: 2, location_id: 21, label: 'Workshop › Loan shelf' }, away: true, since: null, moves: [], standin: null },
    )
    const w = await open({ currentStatus: 'in_repair', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_service')
    const section = w.get('[data-testid="standin-return"]')
    const ticks = section.findAll('input[type="checkbox"]')
    expect(ticks.map((c) => (c.element as HTMLInputElement).checked)).toEqual([true, true])
    expect(ticks.map((c) => c.attributes('data-label'))).toEqual(['asset-standin-return-usual', 'asset-standin-return-end'])
    await submit(w)
    const body = sent()
    expect(body.return_to_usual).toBe(true)
    expect(body.end_standin).toEqual({})
    // Never beside a move somewhere else.
    expect(body).not.toHaveProperty('move_to')
    expect(body).not.toHaveProperty('standin')
  })

  it('leaves the stand-in running when its tick is cleared', async () => {
    places.whereabouts.mockResolvedValue({ asset_id: 7, current: BENCH, usual: STUDIO_B, away: true, since: null, moves: [], standin: liveStandin(true) })
    const w = await open({ currentStatus: 'in_repair', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_service')
    // A described item has no place of its own to be sent back to.
    await byLabel(w, 'asset-standin-return-end-described').setValue(false)
    await submit(w)
    expect(sent().return_to_usual).toBe(true)
    expect(sent()).not.toHaveProperty('end_standin')
  })

  it('does not assume the stand-in ends, or send the asset home, when it leaves for good', async () => {
    places.whereabouts.mockResolvedValue({ asset_id: 7, current: BENCH, usual: STUDIO_B, away: true, since: null, moves: [], standin: liveStandin() })
    const w = await open({ currentStatus: 'in_repair', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'retired')
    const section = w.get('[data-testid="standin-return"]')
    const ticks = section.findAll('input[type="checkbox"]')
    expect(ticks).toHaveLength(1)
    expect((ticks[0].element as HTMLInputElement).checked).toBe(false)
    await submit(w)
    expect(sent()).not.toHaveProperty('return_to_usual')
    expect(sent()).not.toHaveProperty('end_standin')
  })

  it('never sends a return beside a move away', async () => {
    // Sent for repair again while still away: the rows are the going-away ones.
    places.whereabouts.mockResolvedValue({ asset_id: 7, current: BENCH, usual: STUDIO_B, away: true, since: null, moves: [], standin: null })
    const w = await open({ currentStatus: 'in_service', assetName: 'Camera 2' })
    await choose(w, 'asset-lifecycle-modal-to-status', 'in_repair')
    expect(w.find('[data-testid="standin-return"]').exists()).toBe(false)
    await w.get('[data-place-field="asset-standin-where-going"]').trigger('click')
    await submit(w)
    expect(sent().move_to).toEqual({ site_id: 2, location_id: 20 })
    expect(sent()).not.toHaveProperty('return_to_usual')
  })
})
