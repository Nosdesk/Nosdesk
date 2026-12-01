import { afterEach, describe, expect, it, vi } from 'vitest'

// Maps and geocoding exist only on a server whose operator turned location on.
// `/api/config` says so, with where map tiles come from; a server with
// location off, or one that predates it, sends neither key.
const api = vi.hoisted(() => ({ get: vi.fn() }))
vi.mock('@nosdesk/core/apiClient', () => ({ default: api }))

const config = await import('@nosdesk/core/services/instanceConfig')

async function serverConfig(extra: Record<string, unknown>) {
  config.resetInstanceConfig()
  api.get.mockResolvedValue({
    data: { workspace_routing: 'host', deployment_mode: 'self_hosted', ...extra },
  })
  await config.fetchInstanceConfig()
}

afterEach(() => {
  config.resetInstanceConfig()
  api.get.mockReset()
})

describe('location in the instance config', () => {
  it('is off, with no tile host, when the server sends nothing about it', async () => {
    await serverConfig({})
    expect(config.isLocationEnabled()).toBe(false)
    expect(config.getTileBase()).toBeNull()
  })

  it('takes the tile host when location is on', async () => {
    await serverConfig({ location_enabled: true, tile_base: 'https://maps.nosdesk.com' })
    expect(config.isLocationEnabled()).toBe(true)
    expect(config.getTileBase()).toBe('https://maps.nosdesk.com')
  })

  it('keeps tiles off when the server turned them off', async () => {
    await serverConfig({ location_enabled: true, tile_base: null })
    expect(config.isLocationEnabled()).toBe(true)
    expect(config.getTileBase()).toBeNull()
  })

  it('ignores a tile host sent without location on, and forgets it on reset', async () => {
    await serverConfig({ tile_base: 'https://maps.nosdesk.com' })
    expect(config.getTileBase()).toBeNull()
    await serverConfig({ location_enabled: true, tile_base: 'https://maps.nosdesk.com' })
    config.resetInstanceConfig()
    expect(config.isLocationEnabled()).toBe(false)
    expect(config.getTileBase()).toBeNull()
  })
})
