import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

const list = vi.hoisted(() => vi.fn())
vi.mock('@/services/savedViewsService', () => ({ savedViewsService: { list } }))

import { useSavedViewsStore } from '@/stores/savedViews'

describe('saved views load status', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    list.mockReset()
  })

  it('reads idle, then loading, then loaded', async () => {
    let release: (rows: unknown[]) => void = () => {}
    list.mockReturnValue(new Promise((resolve) => (release = resolve)))
    const store = useSavedViewsStore()
    const status = store.loadStatus(null)
    expect(status.value).toBe('idle')
    const done = store.ensureLoaded(null)
    expect(status.value).toBe('loading')
    release([])
    await done
    expect(status.value).toBe('loaded')
  })

  it('reads failed when the load fails, and loaded once a retry works', async () => {
    list.mockRejectedValueOnce(new Error('offline'))
    const store = useSavedViewsStore()
    const status = store.loadStatus(null)
    await store.ensureLoaded(null)
    expect(status.value).toBe('failed')
    list.mockResolvedValueOnce([])
    await store.ensureLoaded(null)
    expect(status.value).toBe('loaded')
  })
})
