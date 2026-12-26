import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { LocationCredits, LocationPack } from '@nosdesk/core/services/placesAdminService'

// The page every map's credit links to: OpenStreetMap's credit and licence,
// the tiles, and every address pack's notice, word for word.

const api = vi.hoisted(() => ({ getCredits: vi.fn(), getAdmin: vi.fn(), retryBackfill: vi.fn() }))
vi.mock('@nosdesk/core/services/placesAdminService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesAdminService')>()),
  placesAdminService: api,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
const server = vi.hoisted(() => ({ enabled: true, base: 'https://maps.nosdesk.com' as string | null, version: '20261103' }))
vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/instanceConfig')>()),
  isLocationEnabled: () => server.enabled,
  getTileBase: () => (server.enabled ? server.base : null),
  getTileArchiveVersion: () => (server.enabled ? server.version : null),
}))

import PlaceCreditsView from '@/views/PlaceCreditsView.vue'

const pack = (over: Partial<LocationPack> = {}): LocationPack => ({
  file: 'au.pack',
  country: 'AU',
  source: 'G-NAF August 2026',
  addresses: 10879808,
  licences: [{ name: 'Open G-NAF End User Licence Agreement', url: 'https://data.gov.au/eula.pdf' }],
  sources_url: null,
  notice:
    'G-NAF © Geoscape Australia licensed by the Commonwealth of Australia.\nhttps://data.gov.au/data/dataset/geocoded-national-address-file-g-naf',
  notice_from: 'file',
  ...over,
})

const credits = (packs: LocationPack[]): LocationCredits => ({
  location_enabled: true,
  tiles: { base: 'https://maps.nosdesk.com', archive_version: '20261103', nosdesk_host: true },
  packs,
})

let wrapper: VueWrapper | null = null

async function mount(): Promise<VueWrapper> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { template: '<div />' } }],
  })
  await router.push('/places/credits')
  wrapper = mountWithProviders(PlaceCreditsView, {}, {}, [PiniaColada, router])
  await flushPromises()
  return wrapper
}

beforeEach(() => {
  server.enabled = true
  server.base = 'https://maps.nosdesk.com'
  api.getCredits.mockResolvedValue(
    credits([
      pack(),
      pack({
        file: 'nz.pack',
        country: 'NZ',
        source: 'Overture 2026-10-21.0 addresses',
        licences: [{ name: 'CC BY 4.0', url: 'https://creativecommons.org/licenses/by/4.0/' }],
        sources_url: 'https://docs.overturemaps.org/attribution/',
        notice: 'Contains data sourced from the LINZ Data Service licensed for reuse under CC BY 4.0.',
        notice_from: 'built_in',
      }),
      pack({ file: 'us-local.pack', country: 'US', source: 'County addresses', licences: [], notice: null, notice_from: null }),
    ]),
  )
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
})

describe('PlaceCreditsView', () => {
  it("credits OpenStreetMap as its guidelines ask: the credit linked to the copyright page, and the licence named", async () => {
    const w = await mount()
    const osm = w.find('[data-testid="credits-osm"]')
    expect(osm.find('a[href="https://www.openstreetmap.org/copyright"]').text()).toBe('OpenStreetMap contributors')
    expect(osm.text()).toContain('© OpenStreetMap contributors')
    expect(osm.text()).toContain('which is made available here under the Open Database License (ODbL)')
    expect(osm.find('a[href="https://opendatacommons.org/licenses/odbl/1-0/"]').text()).toBe('Open Database License (ODbL)')
    expect(w.text()).toContain('Protomaps')
    expect(w.text()).toContain('ESA WorldCover project 2020')
    expect(w.find('a[href="https://github.com/Nosdesk/woopwoop"]').text()).toBe('WoopWoop tiles')
    expect(w.find('[data-testid="credits-tiles"]').text()).toContain('maps.nosdesk.com')
  })

  it("shows every pack's notice, word for word, with its licences", async () => {
    const w = await mount()
    const { packs } = await api.getCredits.mock.results[0]!.value
    expect(packs).toHaveLength(3)
    for (const p of packs as LocationPack[]) {
      const card = w.find(`[data-testid="credits-pack-${p.file}"]`)
      expect(card.exists(), p.file).toBe(true)
      if (p.notice) {
        expect(card.find('[data-testid="credits-pack-notice"]').text()).toBe(p.notice)
      } else {
        expect(card.find('[data-testid="credits-pack-no-notice"]').text()).toBe('place-credits-pack-no-notice')
      }
      for (const l of p.licences) expect(card.text()).toContain(l.name)
    }
    const au = w.find('[data-testid="credits-pack-au.pack"]')
    expect(au.find('a[href="https://data.gov.au/data/dataset/geocoded-national-address-file-g-naf"]').exists()).toBe(true)
    expect(w.find('[data-testid="credits-pack-nz.pack"] a[href="https://docs.overturemaps.org/attribution/"]').text()).toBe(
      'place-credits-pack-sources',
    )
  })

  it('links the privacy policy for Nosdesk’s own tile host, and not for another', async () => {
    let w = await mount()
    expect(w.find('[data-testid="credits-privacy-policy"]').attributes('href')).toBe('https://nosdesk.com/privacy')
    w.unmount()
    server.base = 'https://tiles.example.com'
    w = await mount()
    expect(w.find('[data-testid="credits-privacy-tiles"]').exists()).toBe(true)
    expect(w.find('[data-testid="credits-privacy-policy"]').exists()).toBe(false)
  })

  it('says when the server has no packs, and when maps are off', async () => {
    api.getCredits.mockResolvedValue(credits([]))
    let w = await mount()
    expect(w.find('[data-testid="credits-no-packs"]').exists()).toBe(true)
    w.unmount()
    server.enabled = false
    api.getCredits.mockResolvedValue({ location_enabled: false, tiles: null, packs: [] })
    w = await mount()
    expect(w.find('[data-testid="credits-tiles"]').text()).toContain('place-credits-maps-off')
    expect(w.find('[data-testid="credits-no-packs"]').exists()).toBe(false)
    expect(w.find('[data-testid="credits-privacy-tiles"]').exists()).toBe(false)
  })
})
