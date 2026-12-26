import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import type { Site } from '@nosdesk/core/types/places'

const places = vi.hoisted(() => ({ createSite: vi.fn(), updateSite: vi.fn() }))
vi.mock('@nosdesk/core/services/placesService', () => ({ placesService: places }))
vi.mock('fluent-vue', () => ({ useFluent: () => ({ $t: (key: string) => key }) }))
vi.mock('@/queries/workspaceQuery', () => ({ useWorkspaceQueryCache: () => ({ invalidateQueries: vi.fn() }) }))
vi.mock('@/composables/useClients', () => ({ useClients: () => ({ shown: ref(false) }) }))
vi.mock('@/components/clients/ClientPicker.vue', () => ({ default: { template: '<div />' } }))
vi.mock('@/components/Modal.vue', () => ({
  default: defineComponent({ setup: (_, { slots }) => () => h('div', [slots.default?.(), slots.footer?.()]) }),
}))
vi.mock('@/components/ticketComponents/UserPicker.vue', () => ({
  default: defineComponent({ name: 'UserPicker', props: ['modelValue', 'type', 'placeholder'], emits: ['update:modelValue'], template: '<div />' }),
}))

import SiteFormModal from '../SiteFormModal.vue'

const HOME = {
  id: 9, name: 'Raman house', client_id: null, street: '27 Earl St', city: 'Windsor', region: null, postal_code: null,
  country: null, notes: null, residential: true, origin_person_uuid: null,
} as unknown as Site

const open = (site: Site | null = null) =>
  mount(SiteFormModal, { props: { show: true, site }, global: { mocks: { $t: (key: string) => key } } })
type W = ReturnType<typeof open>
const picker = (w: W) => w.findComponent({ name: 'UserPicker' })
const homeToggle = (w: W) => w.findComponent({ name: 'ToggleSwitch' })
const save = async (w: W) => {
  await w.find('[data-testid="site-form"]').trigger('submit')
  await flushPromises()
}

beforeEach(() => {
  places.createSite.mockReset().mockResolvedValue(HOME)
  places.updateSite.mockReset().mockResolvedValue(HOME)
})

describe('who lives at a home', () => {
  it('is asked only of a home, and may be left unsaid', async () => {
    const w = open()
    expect(picker(w).exists()).toBe(false)
    await w.find('input').setValue('Raman house')
    homeToggle(w).vm.$emit('update:modelValue', true)
    await flushPromises()
    expect(picker(w).exists()).toBe(true)
    await save(w)
    expect(places.createSite.mock.calls[0][0]).toMatchObject({ residential: true })
    expect(places.createSite.mock.calls[0][0]).not.toHaveProperty('origin_person_uuid')
  })

  it('is saved alone when it is all that changed, and can be cleared', async () => {
    const w = open(HOME)
    picker(w).vm.$emit('update:modelValue', 'u1')
    await save(w)
    expect(places.updateSite).toHaveBeenCalledWith(9, { origin_person_uuid: 'u1' })

    const named = open({ ...HOME, origin_person_uuid: 'u1' })
    expect(picker(named).props('modelValue')).toBe('u1')
    picker(named).vm.$emit('update:modelValue', '')
    await save(named)
    expect(places.updateSite).toHaveBeenLastCalledWith(9, { origin_person_uuid: null })
  })
})
