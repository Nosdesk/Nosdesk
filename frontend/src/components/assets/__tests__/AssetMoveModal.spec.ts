import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { FluentBundle } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import { createPinia } from 'pinia'
import { PiniaColada } from '@pinia/colada'
import '@/test/mountWithProviders'
import { getDateConfig, setDateConfig } from '@nosdesk/core/utils/dateUtils'
import type { SiteChoice } from '@/components/places/picker/pickerModel'

// The Move dialog: the tick that decides between a new usual place and a
// trip, the body it sends, a backdated day, the same dialog moving several
// assets at once, and an asset's first place offering the site's client.

const places = vi.hoisted(() => ({ move: vi.fn(), moveMany: vi.fn() }))
const clients = vi.hoisted(() => ({ setAssetClient: vi.fn() }))
vi.mock('@nosdesk/core/services/clientsService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/clientsService')>()),
  clientsService: clients,
}))
vi.mock('@/composables/useClients', async () => {
  const { computed } = await import('vue')
  return { useClients: () => ({ shown: computed(() => true) }) }
})
const toast = vi.hoisted(() => ({ success: vi.fn(), info: vi.fn(), error: vi.fn() }))

vi.mock('@nosdesk/core/services/assetPlaceService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetPlaceService')>()),
  assetPlaceService: places,
}))
vi.mock('@nosdesk/core/stores/toast', () => ({ useToastStore: () => toast }))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))

import * as pool from '@nosdesk/core/sync/pool'
import AssetMoveModal from '../AssetMoveModal.vue'

const STUDIO_A: SiteChoice = { kind: 'site', siteId: 3, locationId: 12, label: 'Head office › Studio A' }

// The field hands back a place on a click, as the picker would.
const stubs = {
  Modal: defineComponent({
    props: { show: Boolean, title: String },
    setup: (props, { slots }) => () => h('div', { 'data-title': props.title }, [slots.default?.(), slots.footer?.()]),
  }),
  PlaceField: defineComponent({
    props: { modelValue: Object, nearSiteId: Number },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('button', { 'data-testid': 'to', 'data-near': props.nearSiteId, onClick: () => emit('update:modelValue', STUDIO_A) }),
  }),
  DatePicker: defineComponent({
    props: { modelValue: String, max: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('input', {
        'data-testid': 'when',
        'data-max': props.max,
        value: props.modelValue,
        onInput: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).value),
      }),
  }),
  Checkbox: defineComponent({
    props: { modelValue: Boolean, label: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('input', {
        type: 'checkbox',
        'data-testid': 'usual',
        'data-label': props.label,
        checked: props.modelValue,
        onChange: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).checked),
      }),
  }),
  // The client line hands back "none" on a click.
  ClientPicker: defineComponent({
    props: { modelValue: Number },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('button', { 'data-value': String(props.modelValue), onClick: () => emit('update:modelValue', null) }),
  }),
  FormInput: defineComponent({
    props: { modelValue: String },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('input', {
        'data-testid': 'note',
        value: props.modelValue,
        onInput: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).value),
      }),
  }),
}

let wrapper: VueWrapper | null = null

async function open(props: Record<string, unknown>): Promise<VueWrapper> {
  wrapper = mount(AssetMoveModal, {
    props: { show: true, ...props },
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
  return wrapper
}

const usual = (w: VueWrapper) => w.get('[data-testid="usual"]').element as HTMLInputElement

async function submit(w: VueWrapper) {
  await w.get('[data-testid="asset-move-submit"]').trigger('click')
  await flushPromises()
}

const saved = getDateConfig()

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(new Date('2026-12-02T03:00:00Z'))
  setDateConfig({ defaultTimezone: 'UTC', defaultLocale: 'en-US' })
  places.move.mockResolvedValue({ move: { id: 1 }, asset: { id: 7 } })
  places.moveMany.mockResolvedValue({ moved: [7, 8], already_there: [9] })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  vi.useRealTimers()
  setDateConfig(saved)
  vi.clearAllMocks()
})

describe('AssetMoveModal', () => {
  it('starts as a new usual place, unless the asset is out for repair or on loan', async () => {
    expect(usual(await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service' })).checked).toBe(true)
    wrapper!.unmount()
    expect(usual(await open({ assetId: 7, assetName: 'Camera 1', status: 'in_repair' })).checked).toBe(false)
    wrapper!.unmount()
    expect(usual(await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service', onLoan: true })).checked).toBe(false)
  })

  it('waits for a place, then sends where, and nothing it was not told', async () => {
    const w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service', nearSiteId: 3 })
    expect(w.get('[data-testid="to"]').attributes('data-near')).toBe('3')
    expect(w.get('[data-testid="asset-move-submit"]').attributes('disabled')).toBeDefined()
    await submit(w)
    expect(places.move).not.toHaveBeenCalled()

    await w.get('[data-testid="to"]').trigger('click')
    await submit(w)
    // Today is the server's to date; no note, no ticket.
    expect(places.move).toHaveBeenCalledWith(7, { site_id: 3, location_id: 12, sets_home: true })
    expect(w.emitted('moved')?.[0]).toEqual([{ moved: [7], alreadyThere: [] }])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('backdates a move to another day, with its note and its ticket', async () => {
    const w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_repair', ticketId: 412 })
    // No day after today can be picked.
    expect(w.get('[data-testid="when"]').attributes('data-max')).toBe('2026-12-02')
    await w.get('[data-testid="to"]').trigger('click')
    await w.get('[data-testid="when"]').setValue('2026-11-20')
    await w.get('[data-testid="note"]').setValue('  Back from the bench  ')
    await submit(w)
    expect(places.move).toHaveBeenCalledWith(7, {
      site_id: 3,
      location_id: 12,
      sets_home: false,
      occurred_at: '2026-11-20T12:00:00.000Z',
      note: 'Back from the bench',
      ticket_id: 412,
    })
  })

  it('says so when the asset was already there', async () => {
    places.move.mockResolvedValue({ move: null, asset: { id: 7 } })
    const w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service' })
    await w.get('[data-testid="to"]').trigger('click')
    await submit(w)
    expect(toast.info).toHaveBeenCalledTimes(1)
    expect(w.emitted('moved')?.[0]).toEqual([{ moved: [], alreadyThere: [7] }])
  })

  it('moves several at once, as a trip unless ticked, and reports the count', async () => {
    const w = await open({ assetIds: [7, 8, 9] })
    expect(w.get('[data-title]').attributes('data-title')).toBe('asset-move-title-many')
    expect(usual(w).checked).toBe(false)
    expect(usual(w).dataset.label).toBe('asset-move-usual-many')
    await w.get('[data-testid="to"]').trigger('click')
    await submit(w)
    expect(places.moveMany).toHaveBeenCalledWith([7, 8, 9], { site_id: 3, location_id: 12, sets_home: false })
    expect(places.move).not.toHaveBeenCalled()
    expect(toast.success).toHaveBeenCalledWith('asset-move-done-many-some')
    expect(w.emitted('moved')?.[0]).toEqual([{ moved: [7, 8], alreadyThere: [9] }])
  })

  describe("an asset's first place", () => {
    // Studio A is at Acme Freight's site.
    beforeEach(() => {
      pool.upsert('site', 3, { id: 3, name: 'Head office', client_id: 5 })
      clients.setAssetClient.mockResolvedValue({ id: 7, client_id: 5 })
    })

    it("offers the site's client as whose it is, and sets it with the move", async () => {
      const w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service', firstMove: true })
      expect(w.find('[data-testid="asset-move-client"]').exists()).toBe(false)
      await w.get('[data-testid="to"]').trigger('click')
      expect(w.get('[data-testid="asset-move-client"]').attributes('data-value')).toBe('5')
      await submit(w)
      expect(clients.setAssetClient).toHaveBeenCalledWith(7, 5)
    })

    it('leaves the client alone when someone says it is ours', async () => {
      const w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service', firstMove: true })
      await w.get('[data-testid="to"]').trigger('click')
      await w.get('[data-testid="asset-move-client"]').trigger('click')
      await submit(w)
      expect(places.move).toHaveBeenCalled()
      expect(clients.setAssetClient).not.toHaveBeenCalled()
    })

    it('offers nothing on a later move, or for an asset that has a client', async () => {
      let w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service' })
      await w.get('[data-testid="to"]').trigger('click')
      expect(w.find('[data-testid="asset-move-client"]').exists()).toBe(false)
      w.unmount()
      w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service', firstMove: true, clientId: 9 })
      await w.get('[data-testid="to"]').trigger('click')
      expect(w.find('[data-testid="asset-move-client"]').exists()).toBe(false)
      await submit(w)
      expect(clients.setAssetClient).not.toHaveBeenCalled()
    })
  })

  it('keeps the dialog open and says why when the move is refused', async () => {
    places.move.mockRejectedValue(new Error('nope'))
    const w = await open({ assetId: 7, assetName: 'Camera 1', status: 'in_service' })
    await w.get('[data-testid="to"]').trigger('click')
    await submit(w)
    expect(w.find('[role="alert"]').exists()).toBe(true)
    expect(w.emitted('close')).toBeUndefined()
  })
})
