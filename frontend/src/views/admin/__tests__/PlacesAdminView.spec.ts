import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import type { Ref } from 'vue'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { AdminPlaces } from '@nosdesk/core/services/placesAdminService'
import type { AdminWorkspaceFeatures } from '@nosdesk/core/services/workspaceFeaturesService'

// Admin > Places confirms what is set: the workspace's map and Places area,
// what the server offers, the packs, and how far the map has got.

const api = vi.hoisted(() => ({ getCredits: vi.fn(), getAdmin: vi.fn(), retryBackfill: vi.fn() }))
vi.mock('@nosdesk/core/services/placesAdminService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesAdminService')>()),
  placesAdminService: api,
}))
const featuresApi = vi.hoisted(() => ({ getAdmin: vi.fn(), set: vi.fn() }))
vi.mock('@nosdesk/core/services/workspaceFeaturesService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/workspaceFeaturesService')>()),
  workspaceFeaturesService: featuresApi,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
const server = vi.hoisted(() => ({ enabled: true, base: 'https://maps.nosdesk.com' as string | null }))
vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => {
  const { ref } = await import('vue')
  return {
    ...(await importOriginal<typeof import('@nosdesk/core/services/instanceConfig')>()),
    isLocationEnabled: () => server.enabled,
    getTileBase: () => (server.enabled ? server.base : null),
    getTileArchiveVersion: () => (server.enabled ? '20261103' : null),
    isHostedDeploymentRef: ref(false),
  }
})

import PlacesAdminView from '@/views/admin/PlacesAdminView.vue'
import * as instanceConfig from '@nosdesk/core/services/instanceConfig'

const hosted = instanceConfig.isHostedDeploymentRef as unknown as Ref<boolean>

const counts = (placed: number, waiting: number, notFound: number) => ({
  total: placed + waiting + notFound,
  placed,
  waiting,
  not_found: notFound,
})

function places(over: Partial<AdminPlaces> = {}): AdminPlaces {
  return {
    location_enabled: true,
    tiles: { base: 'https://maps.nosdesk.com', archive_version: '20261103', nosdesk_host: true },
    packs_folder: 'read',
    packs: [
      {
        file: 'au.pack',
        country: 'AU',
        source: 'G-NAF August 2026',
        addresses: 10879808,
        licences: [{ name: 'Open G-NAF End User Licence Agreement', url: null }],
        sources_url: null,
        notice: 'G-NAF © Geoscape Australia.',
        notice_from: 'file',
      },
      {
        file: 'au-local.pack',
        country: 'AU',
        source: 'Council addresses',
        addresses: 1200,
        licences: [],
        sources_url: null,
        notice: null,
        notice_from: null,
      },
    ],
    skipped: [{ file: 'us-oa-UNREVIEWED.pack', reason: 'unreviewed' }],
    default_country: { code: 'AU', from: 'only_country', covered: true },
    backfill: {
      maps_on: true,
      geocoding: true,
      addresses: counts(120, 4, 6),
      sites: counts(12, 0, 0),
      open_tickets: counts(0, 0, 0),
      walking: false,
      walked_at: '2026-12-03T04:02:00Z',
    },
    ...over,
  }
}

function features(maps: 'shown' | 'off' | null, area: 'shown' | 'tucked' = 'shown'): AdminWorkspaceFeatures {
  const feature = (key: string, state: string, kind: 'area' | 'engine') => ({
    key,
    kind,
    state,
    default: state,
    states: kind === 'area' ? ['shown', 'tucked'] : ['shown', 'off'],
    updated_at: null,
    updated_by: null,
  })
  return {
    features: [
      feature('places', area, 'area'),
      ...(maps ? [feature('maps', maps, 'engine')] : []),
    ],
    prompts: { sla_default_untouched: false },
  } as AdminWorkspaceFeatures
}

let wrapper: VueWrapper | null = null

async function mount(): Promise<VueWrapper> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/admin/regional', name: 'admin-regional', component: { template: '<div />' } }, { path: '/:pathMatch(.*)*', component: { template: '<div />' } }],
  })
  await router.push('/admin/places')
  wrapper = mountWithProviders(PlacesAdminView, {}, {}, [PiniaColada, router])
  await flushPromises()
  return wrapper
}

beforeEach(() => {
  server.enabled = true
  server.base = 'https://maps.nosdesk.com'
  hosted.value = false
  api.getAdmin.mockResolvedValue(places())
  featuresApi.getAdmin.mockResolvedValue(features('shown'))
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
})

describe('PlacesAdminView', () => {
  it("confirms the server's settings, naming each one on a self-hosted server", async () => {
    const w = await mount()
    expect(w.find('[data-testid="admin-places-server-maps"]').text()).toContain('admin-places-on')
    expect(w.find('[data-testid="admin-places-server-maps"]').text()).toContain('LOCATION_ENABLED')
    expect(w.find('[data-testid="admin-places-server-tiles"]').text()).toContain('https://maps.nosdesk.com')
    expect(w.find('[data-testid="admin-places-server-tiles"]').text()).toContain('TILE_BASE')
    expect(w.find('[data-testid="admin-places-server-archive"]').text()).toContain('20261103')
    expect(w.find('[data-testid="admin-places-server-packs"]').text()).toContain('admin-places-packs-count')
    expect(w.find('[data-testid="admin-places-privacy-policy"]').attributes('href')).toBe('https://nosdesk.com/privacy')
    expect(w.text()).toContain('admin-places-restart')
  })

  it('names no setting on Cloud, where Nosdesk runs the server', async () => {
    hosted.value = true
    const w = await mount()
    expect(w.text()).not.toContain('LOCATION_ENABLED')
    expect(w.text()).not.toContain('admin-places-restart')
    expect(w.find('[data-testid="admin-places-skipped-us-oa-UNREVIEWED.pack"]').exists()).toBe(false)
  })

  it('lists the packs, flags one with no notice, and links the credits', async () => {
    const w = await mount()
    expect(w.find('[data-testid="admin-places-pack-au.pack"]').text()).toContain('G-NAF August 2026')
    expect(w.find('[data-testid="admin-places-pack-au.pack"]').text()).toContain('Open G-NAF End User Licence Agreement')
    expect(w.find('[data-testid="admin-places-pack-au.pack"] [data-testid="admin-places-pack-no-notice"]').exists()).toBe(false)
    const local = w.find('[data-testid="admin-places-pack-au-local.pack"]')
    expect(local.find('[data-testid="admin-places-pack-no-notice"]').text()).toBe('admin-places-pack-no-notice')
    expect(w.find('[data-testid="admin-places-skipped-us-oa-UNREVIEWED.pack"]').text()).toContain('admin-places-skipped-unreviewed')
    expect(w.find('a[href="/places/credits"]').exists()).toBe(true)
  })

  it('counts what the map has placed in words, zeros left out, and searches again on request', async () => {
    const w = await mount()
    const rows = w.find('[data-testid="admin-places-backfill"]').text()
    expect(rows).toContain('admin-places-backfill-placed')
    expect(rows).toContain('admin-places-backfill-not-found')
    expect(rows).toContain('admin-places-backfill-none')
    api.retryBackfill.mockResolvedValue({
      retried: 6,
      places: places({ backfill: { ...places().backfill!, addresses: counts(120, 10, 0) } }),
    })
    const retry = w.find('[data-testid="admin-places-retry"] button')
    expect(retry.text()).toBe('admin-places-retry')
    await retry.trigger('click')
    await flushPromises()
    expect(api.retryBackfill).toHaveBeenCalledTimes(1)
    expect(w.find('[data-testid="admin-places-retry"]').text()).toContain('admin-places-retried')
  })

  it('asks before turning the map off, then saves the workspace feature', async () => {
    featuresApi.set.mockResolvedValue(features('off'))
    const w = await mount()
    await w.find('[data-testid="admin-places-map"] [role="switch"]').trigger('click')
    await flushPromises()
    expect(featuresApi.set).not.toHaveBeenCalled()
    const confirm = [...document.querySelectorAll('button')].find((b) => b.textContent?.includes('admin-places-map-off-confirm'))
    expect(confirm).toBeDefined()
    confirm!.click()
    await flushPromises()
    expect(featuresApi.set).toHaveBeenCalledWith('maps', 'off')
  })

  it.each([
    ['regional', 'admin-places-country-from-regional'],
    ['locale', 'admin-places-country-from-locale'],
    ['only_country', 'admin-places-country-from-only'],
  ] as const)('says where the default country came from (%s), and links to where it is set', async (from, words) => {
    api.getAdmin.mockResolvedValue(places({ default_country: { code: 'AU', from, covered: true } }))
    const w = await mount()
    const row = w.find('[data-testid="admin-places-country"]')
    expect(row.text()).toContain(words)
    expect(row.find('[data-testid="admin-places-country-change"]').attributes('href')).toBe('/admin/regional')
  })

  it('with location off, says the map is not available and shows only the server rows', async () => {
    server.enabled = false
    api.getAdmin.mockResolvedValue(
      places({ location_enabled: false, tiles: null, packs_folder: null, packs: [], skipped: [], default_country: null, backfill: null }),
    )
    featuresApi.getAdmin.mockResolvedValue(features(null))
    const w = await mount()
    expect(w.find('[data-testid="admin-places-map"]').text()).toContain('admin-places-map-not-offered')
    expect(w.find('[data-testid="admin-places-server-maps"]').text()).toContain('admin-places-off')
    expect(w.find('[data-testid="admin-places-server-maps"]').text()).toContain('admin-places-hint-enabled')
    expect(w.find('[data-testid="admin-places-country"]').exists()).toBe(false)
    expect(w.find('[data-testid="admin-places-packs"]').exists()).toBe(false)
    expect(w.find('[data-testid="admin-places-backfill"]').exists()).toBe(false)
    expect(w.find('[data-testid="admin-places-area"]').exists()).toBe(true)
  })
})
