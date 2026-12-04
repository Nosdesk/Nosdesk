import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { FluentBundle } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import { createPinia } from 'pinia'
import { PiniaColada } from '@pinia/colada'
import '@/test/mountWithProviders'
import type { PlaceChoice } from '../picker/pickerModel'
import { typedLocations } from '../typedLocations'

// Sorting typed locations from Places: ticked strings go inside a site the
// picker names, or one becomes a site of its own with an address the picker
// finds, or a string that already names a site moves its assets there. Each
// is one request that moves the assets too, and a sorted string leaves the
// list at once.

const places = vi.hoisted(() => ({ locationsFromText: vi.fn(), siteFromText: vi.fn(), textToSite: vi.fn() }))
vi.mock('@nosdesk/core/services/placesService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesService')>()),
  placesService: places,
}))
const env = vi.hoisted(() => ({ clients: false }))
vi.mock('@/composables/useClients', async () => {
  const { computed } = await import('vue')
  const names: Record<number, string> = { 5: 'Acme', 6: 'Bolt' }
  return {
    useClients: () => ({ shown: computed(() => env.clients), nameOf: (id: number | null | undefined) => (id == null ? null : (names[id] ?? null)) }),
  }
})
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))

import TypedLocationsModal from '../TypedLocationsModal.vue'

const ROWS = typedLocations([
  { id: 1, location: 'Server room', site_id: null },
  { id: 2, location: 'server room', site_id: null },
  { id: 3, location: 'Comms', site_id: null },
  { id: 4, location: 'Head office L2', site_id: null },
  { id: 5, location: 'Server room', site_id: null },
])

// What the picker answers when its row is clicked, by what it was asked for.
const CHOICES: Record<string, PlaceChoice> = {
  site: { kind: 'site', siteId: 1, locationId: 14, label: 'Head office › Level 2' },
  address: { kind: 'typed', text: '14 Church St, Richmond', label: '14 Church St, Richmond' },
}

const stubs = {
  Modal: defineComponent({
    props: { show: Boolean, title: String },
    setup: (props, { slots }) => () =>
      props.show ? h('div', { 'data-testid': 'modal', 'data-title': props.title }, [slots.default?.(), slots.footer?.()]) : null,
  }),
  PlacePickerHost: defineComponent({
    props: { open: Boolean, accepts: String },
    emits: ['choose', 'close'],
    setup: (props, { emit }) => () =>
      props.open
        ? h('button', { 'data-testid': `picker-${props.accepts}`, onClick: () => emit('choose', CHOICES[props.accepts!]) })
        : null,
  }),
  Checkbox: defineComponent({
    props: { modelValue: Boolean, ariaLabel: String, disabled: Boolean },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () =>
      h('input', {
        type: 'checkbox',
        'data-testid': `tick-${props.ariaLabel}`,
        checked: props.modelValue,
        onChange: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).checked),
      }),
  }),
  FormInput: defineComponent({
    inheritAttrs: false,
    props: { modelValue: String, error: String },
    emits: ['update:modelValue', 'input'],
    setup: (props, { emit, attrs }) => () =>
      h('div', [
        h('input', {
          'data-testid': attrs['data-testid'],
          value: props.modelValue,
          onInput: (e: Event) => {
            emit('update:modelValue', (e.target as HTMLInputElement).value)
            emit('input', e)
          },
        }),
        props.error ? h('p', { 'data-testid': 'name-error' }, props.error) : null,
      ]),
  }),
  ClientPicker: defineComponent({
    props: { modelValue: Number },
    emits: ['update:modelValue'],
    setup: (props, { emit }) => () => h('button', { 'data-testid': 'client', onClick: () => emit('update:modelValue', 5) }),
  }),
}

let wrapper: VueWrapper | null = null

type Site = { id: number; name: string; client_id?: number | null; archived_at?: string | null }

async function open(rows = ROWS, sites: Site[] = []): Promise<VueWrapper> {
  wrapper = mount(TypedLocationsModal, {
    props: { show: true, rows, sites },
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

const listed = (w: VueWrapper) => w.findAll('[data-testid="typed-locations"] li').map((li) => li.find('label').text())
async function tick(w: VueWrapper, text: string, on = true) {
  await w.get(`[data-testid="tick-${text}"]`).setValue(on)
}
const button = (w: VueWrapper, id: string) => w.get(`[data-testid="${id}"]`)

beforeEach(() => {
  env.clients = false
  places.locationsFromText.mockResolvedValue([
    { text: 'Comms', created: true, asset_ids: [3], moved_asset_ids: [3] },
    { text: 'Server room', created: true, asset_ids: [1, 2, 5], moved_asset_ids: [1, 2, 5] },
  ])
  places.siteFromText.mockResolvedValue({ text: 'Server room', site: { id: 9, name: 'Server room' }, asset_ids: [1, 2, 5], moved_asset_ids: [1, 2, 5] })
  places.textToSite.mockResolvedValue({ text: 'Server room', site: { id: 7, name: 'Server room' }, asset_ids: [1, 2, 5], moved_asset_ids: [1, 2, 5] })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.clearAllMocks()
})

describe('TypedLocationsModal', () => {
  it('lists each string once with how many assets carry it', async () => {
    const w = await open()
    expect(listed(w)).toEqual(['Comms', 'Head office L2', 'Server room'])
    expect(w.text()).toContain('places-count-assets')
    expect(button(w, 'typed-put-inside').attributes('disabled')).toBeDefined()
    expect(button(w, 'typed-make-site').attributes('disabled')).toBeDefined()
  })

  it('puts the ticked strings inside the place chosen, moving their assets, and takes them off the list', async () => {
    const w = await open()
    await tick(w, 'Comms')
    await tick(w, 'Server room')
    await button(w, 'typed-put-inside').trigger('click')
    await button(w, 'picker-site').trigger('click')
    await flushPromises()
    expect(places.locationsFromText).toHaveBeenCalledWith(1, ['Comms', 'Server room'], 14, true)
    expect(listed(w)).toEqual(['Head office L2'])
    expect(button(w, 'typed-done').text()).toContain('places-typed-done-inside')
    expect(places.siteFromText).not.toHaveBeenCalled()
  })

  it('keeps a string listed while one of its assets was left where it was', async () => {
    places.locationsFromText.mockResolvedValue([
      { text: 'Comms', created: true, asset_ids: [3], moved_asset_ids: [3] },
      { text: 'Server room', created: true, asset_ids: [1, 2, 5], moved_asset_ids: [1, 2] },
    ])
    const w = await open()
    await tick(w, 'Comms')
    await tick(w, 'Server room')
    await button(w, 'typed-put-inside').trigger('click')
    await button(w, 'picker-site').trigger('click')
    await flushPromises()
    expect(listed(w)).toEqual(['Head office L2', 'Server room'])
  })

  it('makes one string a site named from it, with an address from the picker, in one request', async () => {
    const w = await open()
    await tick(w, 'Server room')
    await tick(w, 'Comms')
    expect(button(w, 'typed-make-site').attributes('disabled'), 'one string at a time').toBeDefined()
    await tick(w, 'Comms', false)
    await button(w, 'typed-make-site').trigger('click')
    expect(w.find('[data-testid="typed-site"]').exists()).toBe(true)
    expect((button(w, 'typed-site-name').element as HTMLInputElement).value).toBe('Server room')

    await button(w, 'typed-site-address').trigger('click')
    await button(w, 'picker-address').trigger('click')
    expect(button(w, 'typed-site-address').text()).toContain('14 Church St, Richmond')
    await button(w, 'typed-site-save').trigger('click')
    await flushPromises()

    expect(places.siteFromText).toHaveBeenCalledWith({
      text: 'Server room',
      name: 'Server room',
      street: '14 Church St, Richmond',
      city: null,
      region: null,
      postal_code: null,
      country: null,
      residential: false,
      client_id: null,
      pin: null,
      move_assets: true,
    })
    expect(w.find('[data-testid="typed-sort"]').exists()).toBe(true)
    expect(listed(w)).toEqual(['Comms', 'Head office L2'])
    expect(button(w, 'typed-done').text()).toContain('places-typed-done-site')
  })

  it('makes a site with no address, renamed, for the client chosen', async () => {
    env.clients = true
    const w = await open()
    await tick(w, 'Head office L2')
    await button(w, 'typed-make-site').trigger('click')
    await button(w, 'typed-site-name').setValue('Head office')
    await button(w, 'client').trigger('click')
    await button(w, 'typed-site-save').trigger('click')
    await flushPromises()
    expect(places.siteFromText).toHaveBeenCalledWith(
      expect.objectContaining({ text: 'Head office L2', name: 'Head office', street: null, client_id: 5, pin: null, move_assets: true }),
    )
  })

  it('keeps a taken name on the form with the reason, and the string on the list', async () => {
    places.siteFromText.mockRejectedValue({ response: { status: 409, data: { code: 'NAME_TAKEN', error: 'taken' } } })
    const w = await open()
    await tick(w, 'Server room')
    await button(w, 'typed-make-site').trigger('click')
    await button(w, 'typed-site-save').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="typed-site"]').exists()).toBe(true)
    expect(w.get('[data-testid="name-error"]').text()).toBe('places-typed-name-taken')
    await w.findAll('button').find((b) => b.text() === 'places-typed-back')!.trigger('click')
    expect(listed(w)).toContain('Server room')
  })

  it('asks for a name before making a site', async () => {
    const w = await open()
    await tick(w, 'Server room')
    await button(w, 'typed-make-site').trigger('click')
    await button(w, 'typed-site-name').setValue('   ')
    await button(w, 'typed-site-save').trigger('click')
    await flushPromises()
    expect(places.siteFromText).not.toHaveBeenCalled()
    expect(w.get('[data-testid="name-error"]').text()).toBe('places-site-name-required')
  })

  it('offers a string that already names a site the move to that site, in one request', async () => {
    const w = await open(ROWS, [
      { id: 7, name: 'server ROOM ' },
      { id: 8, name: 'Comms', archived_at: '2026-12-01T00:00:00Z' },
      { id: 9, name: 'Workshop' },
    ])
    // Only the live site with the string's name, in any case.
    expect(w.findAll('[data-testid^="typed-action-"]').map((b) => b.attributes('data-testid'))).toEqual(['typed-action-move-7'])
    const row = w.get('li[data-key="server room"]')
    expect(row.get('[data-testid="typed-action-move-7"]').text()).toBe('places-typed-move-to')

    await button(w, 'typed-action-move-7').trigger('click')
    await flushPromises()
    expect(places.textToSite).toHaveBeenCalledWith(7, 'Server room')
    expect(places.siteFromText).not.toHaveBeenCalled()
    expect(places.locationsFromText).not.toHaveBeenCalled()
    expect(listed(w)).toEqual(['Comms', 'Head office L2'])
    expect(button(w, 'typed-done').text()).toBe('places-typed-done-move')
  })

  it('offers each client’s site of that name, and keeps the string listed when the move is refused', async () => {
    env.clients = true
    places.textToSite.mockRejectedValue({ response: { status: 422, data: { error: 'the site is archived' } } })
    const w = await open(ROWS, [
      { id: 11, name: 'Comms', client_id: 6 },
      { id: 10, name: 'Comms', client_id: 5 },
    ])
    const comms = w.get('li[data-key="comms"]')
    expect(comms.findAll('[data-testid^="typed-action-"]').map((b) => b.attributes('data-testid'))).toEqual([
      'typed-action-move-10',
      'typed-action-move-11',
    ])
    await button(w, 'typed-action-move-11').trigger('click')
    await flushPromises()
    expect(places.textToSite).toHaveBeenCalledWith(11, 'Comms')
    expect(listed(w)).toContain('Comms')
    expect(w.find('[data-testid="typed-done"]').exists()).toBe(false)
  })

  it('says so once nothing is left to sort', async () => {
    const w = await open([])
    expect(w.find('[data-testid="typed-none"]').exists()).toBe(true)
    expect(w.find('[data-testid="typed-put-inside"]').exists()).toBe(false)
  })
})
