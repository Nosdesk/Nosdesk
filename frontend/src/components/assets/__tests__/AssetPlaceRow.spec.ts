import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount, RouterLinkStub, type VueWrapper } from '@vue/test-utils'
import { FluentBundle } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import { createPinia } from 'pinia'
import { PiniaColada } from '@pinia/colada'
import '@/test/mountWithProviders'
import * as pool from '@nosdesk/core/sync/pool'
import type { AssetStandinEntry, AssetWhereabouts } from '@nosdesk/core/types/asset'
import { getDateConfig, setDateConfig } from '@nosdesk/core/utils/dateUtils'

// The asset's Place row: one line when it is where it lives, the sentence
// and both places when it is away, the stand-in turned to face the asset,
// and the typed location kept as a note only while it adds something.

const places = vi.hoisted(() => ({ whereabouts: vi.fn() }))
const standins = vi.hoisted(() => ({ end: vi.fn() }))

vi.mock('@nosdesk/core/services/assetPlaceService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetPlaceService')>()),
  assetPlaceService: places,
}))
vi.mock('@nosdesk/core/services/assetStandinService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/assetStandinService')>()),
  assetStandinService: standins,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))
vi.mock('@/composables/useSyncActions', () => ({ useSyncActions: () => {} }))

import AssetPlaceRow from '../AssetPlaceRow.vue'

const STUDIO_B = { site_id: 1, location_id: 13, label: 'Head office › Studio B' }
const BENCH = { site_id: 2, location_id: 20, label: 'Workshop › Bench' }

function whereabouts(extra: Partial<AssetWhereabouts> = {}): AssetWhereabouts {
  return { asset_id: 14, current: STUDIO_B, usual: STUDIO_B, away: false, since: '2026-03-03T01:00:00Z', moves: [], standin: null, ...extra }
}

function span(role: 'original' | 'standin', described = false): AssetStandinEntry {
  return {
    id: 5,
    role,
    original: { id: 14, name: 'Camera 2', asset_tag: 'CAM-002' },
    standin: described ? null : { id: 21, name: 'Loaner camera 4', asset_tag: 'CAM-L04' },
    standin_label: described ? 'Rental from Videocraft' : 'Loaner camera 4',
    described,
    place: STUDIO_B,
    started_at: '2026-03-03T01:00:00Z',
    ended_at: null,
    end_reason: null,
    days: 3,
    ticket_id: 412,
    record_id: null,
    loan_id: null,
  }
}

const stubs = {
  RouterLink: RouterLinkStub,
  AssetMoveModal: defineComponent({
    props: { show: Boolean, nearSiteId: Number },
    setup: (props) => () => h('div', { 'data-testid': 'move-modal', 'data-show': String(props.show), 'data-near': props.nearSiteId }),
  }),
  Modal: defineComponent({
    props: { show: Boolean },
    setup: (props, { slots }) => () => (props.show ? h('div', [slots.default?.(), slots.footer?.()]) : null),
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
}

let wrapper: VueWrapper | null = null

async function render(props: Record<string, unknown> = {}): Promise<VueWrapper> {
  wrapper = mount(AssetPlaceRow, {
    props: { assetId: 14, assetName: 'Camera 2', canMove: true, ...props },
    slots: { note: '<span data-testid="typed">typed text</span>' },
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

const saved = getDateConfig()

beforeEach(() => {
  setDateConfig({ defaultTimezone: 'UTC', defaultLocale: 'en-US' })
  pool.upsert('site', 1, {
    id: 1,
    name: 'Head office',
    residential: false,
    address: '14 Church St, Richmond VIC 3121',
    latitude: -37.8183,
    longitude: 144.998,
    precision: 'house',
    place_confirmed: true,
    archived_at: null,
  })
  standins.end.mockResolvedValue({})
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.remove('site', 1)
  setDateConfig(saved)
  vi.clearAllMocks()
})

describe('AssetPlaceRow', () => {
  it('is one line, with the address, when the asset is where it lives', async () => {
    places.whereabouts.mockResolvedValue(whereabouts())
    const w = await render({ locationText: 'Studio B' })
    expect(w.get('[data-testid="asset-place"]').attributes('data-state')).toBe('home')
    expect(w.text()).toContain('Studio B')
    expect(w.text()).toContain('14 Church St, Richmond VIC 3121')
    expect(w.text()).not.toContain('asset-place-usually')
    expect(w.find('[data-testid="asset-place-away"]').exists()).toBe(false)
    // The path opens the location's page.
    expect(w.findComponent(RouterLinkStub).props('to')).toBe('/places/1/13')
    // Text that only repeats the place is not shown again.
    expect(w.find('[data-testid="asset-place-note"]').exists()).toBe(false)
    expect(w.get('[data-testid="asset-place-move"]').text()).toBe('asset-place-move')
  })

  it('says it is away, since when, and shows both places', async () => {
    places.whereabouts.mockResolvedValue(whereabouts({ current: BENCH, away: true }))
    const w = await render({ locationText: 'Shelf 3, blue crate' })
    expect(w.get('[data-testid="asset-place"]').attributes('data-state')).toBe('away')
    expect(w.get('[data-testid="asset-place-away"]').text()).toBe('asset-place-away-since')
    const text = w.text()
    expect(text).toContain('asset-place-now-at')
    expect(text).toContain('Bench')
    expect(text).toContain('asset-place-usually')
    expect(text).toContain('Studio B')
    // What someone typed says more than the place does: kept as a note.
    expect(w.find('[data-testid="typed"]').exists()).toBe(true)
    // Move opens on the site it is at now.
    await w.get('[data-testid="asset-place-move"]').trigger('click')
    const modal = w.get('[data-testid="move-modal"]')
    expect([modal.attributes('data-show'), modal.attributes('data-near')]).toEqual(['true', '2'])
  })

  it('turns the stand-in sentence to face the original, and ends it with both parts ticked', async () => {
    places.whereabouts.mockResolvedValue(whereabouts({ current: BENCH, away: true, standin: span('original') }))
    const w = await render()
    const line = w.get('[data-testid="asset-place-standin"]')
    expect(line.text()).toContain('Loaner camera 4')
    expect(line.text()).toContain('asset-place-is-standing-in')
    expect(line.findComponent(RouterLinkStub).props('to')).toBe('/assets/21')

    await w.get('[data-testid="asset-place-end-standin"]').trigger('click')
    // The stand-in's own usual place is read as the dialog opens.
    await flushPromises()
    expect(w.findAll('input[type="checkbox"]')).toHaveLength(2)
    await w.get('[data-testid="asset-standin-end-submit"]').trigger('click')
    await flushPromises()
    expect(standins.end).toHaveBeenCalledWith(5, { return_original: true, return_standin: true })
    expect(w.emitted('changed')).toHaveLength(1)
  })

  it('turns it to face the stand-in, and a described item has no page and nowhere to go back to', async () => {
    places.whereabouts.mockResolvedValue(whereabouts({ asset_id: 21, standin: span('standin') }))
    const facing = await render({ assetId: 21, assetName: 'Loaner camera 4' })
    const line = facing.get('[data-testid="asset-place-standin"]')
    expect(line.text()).toContain('asset-place-standing-in-for')
    expect(line.text()).toContain('Camera 2')
    expect(line.findComponent(RouterLinkStub).props('to')).toBe('/assets/14')
    facing.unmount()

    places.whereabouts.mockResolvedValue(whereabouts({ current: BENCH, away: true, standin: span('original', true) }))
    const described = await render()
    const rental = described.get('[data-testid="asset-place-standin"]')
    expect(rental.text()).toContain('Rental from Videocraft')
    expect(rental.findComponent(RouterLinkStub).exists()).toBe(false)
    await described.get('[data-testid="asset-place-end-standin"]').trigger('click')
    await flushPromises()
    expect(described.findAll('input[type="checkbox"]')).toHaveLength(1)
    await described.get('[data-testid="asset-standin-end-submit"]').trigger('click')
    await flushPromises()
    expect(standins.end).toHaveBeenCalledWith(5, { return_original: true })
  })

  it('offers no line to send back an asset that has no usual place, and sends neither', async () => {
    // Both moved as a trip and never had a usual place: each stays put.
    places.whereabouts.mockResolvedValue(whereabouts({ current: BENCH, usual: null, away: false, standin: span('original') }))
    const w = await render()
    await w.get('[data-testid="asset-place-end-standin"]').trigger('click')
    await flushPromises()
    expect(w.findAll('input[type="checkbox"]')).toHaveLength(0)
    expect(w.get('[data-testid="asset-standin-end"]').text()).not.toContain('asset-standin-end-hint')
    expect(w.get('[data-testid="asset-standin-end"]').text()).toContain('asset-standin-end-nothing-to-return')
    await w.get('[data-testid="asset-standin-end-submit"]').trigger('click')
    await flushPromises()
    expect(standins.end).toHaveBeenCalledWith(5, { return_original: false, return_standin: false })
  })

  it('says there is no place yet, keeps the typed text, and offers to set one', async () => {
    places.whereabouts.mockResolvedValue(whereabouts({ current: null, usual: null, since: null }))
    const w = await render({ locationText: 'Store room A' })
    expect(w.get('[data-testid="asset-place"]').attributes('data-state')).toBe('none')
    expect(w.text()).toContain('asset-place-none')
    expect(w.find('[data-testid="typed"]').exists()).toBe(true)
    expect(w.get('[data-testid="asset-place-move"]').text()).toBe('asset-place-set')
  })

  it('offers no move and no way to end a stand-in to someone who cannot move it', async () => {
    places.whereabouts.mockResolvedValue(whereabouts({ current: BENCH, away: true, standin: span('original') }))
    const w = await render({ canMove: false })
    expect(w.find('[data-testid="asset-place-move"]').exists()).toBe(false)
    expect(w.find('[data-testid="asset-place-end-standin"]').exists()).toBe(false)
    expect(w.find('[data-testid="move-modal"]').exists()).toBe(false)
  })
})
