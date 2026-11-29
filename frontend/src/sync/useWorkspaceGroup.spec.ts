import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { defineComponent, h, nextTick, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'

type LoadState = 'idle' | 'loading' | 'ready' | 'reconnecting' | 'failed'
const lifecycle = vi.hoisted(() => ({
  subscribe: vi.fn(async () => {}),
  retrySyncLoad: vi.fn(async () => {}),
  load: { value: 'loading' as LoadState },
  groups: [] as Array<string | null | undefined>,
}))
vi.mock('@/sync/lifecycle', async () => {
  const { computed, ref, toValue } = await import('vue')
  const r = ref<LoadState>('loading')
  lifecycle.load = r
  return {
    subscribe: lifecycle.subscribe,
    retrySyncLoad: lifecycle.retrySyncLoad,
    // One load state for every group; the group asked for is recorded.
    useSyncLoadState: (group: unknown) =>
      computed(() => {
        lifecycle.groups.push(toValue(group as () => string | null))
        return r.value
      }),
  }
})
const workspaceId = ref<number | null>(7)
vi.mock('@/stores/myWorkspaces', () => ({
  useMyWorkspacesStore: () => ({ activeWorkspaceId: workspaceId }),
}))
vi.mock('pinia', async (orig) => ({
  ...(await orig<typeof import('pinia')>()),
  storeToRefs: (s: unknown) => s,
}))

import { useWorkspaceGroupSubscription } from '@/sync/useWorkspaceGroup'

function mountIt() {
  let out!: ReturnType<typeof useWorkspaceGroupSubscription>
  const C = defineComponent({
    setup() {
      out = useWorkspaceGroupSubscription()
      return () => h('div')
    },
  })
  const w = mount(C)
  return { w, out }
}

beforeEach(() => {
  setActivePinia(createPinia())
  lifecycle.subscribe.mockClear()
  lifecycle.retrySyncLoad.mockClear()
  lifecycle.load.value = 'loading'
  lifecycle.groups = []
})

// `ready` clears loading states whatever happened; `populated` says the
// pool reflects the server, which is what a first-run decision needs.
describe('useWorkspaceGroupSubscription', () => {
  it('is ready but not populated when the bootstrap did not complete', async () => {
    const { w, out } = mountIt()
    await flushPromises()
    expect(lifecycle.subscribe).toHaveBeenCalledWith('workspace:7')
    expect(out.ready.value).toBe(true)
    expect(out.populated.value).toBe(false)
    w.unmount()
  })

  it('becomes populated when a deferred bootstrap completes later', async () => {
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.populated.value).toBe(false)
    lifecycle.load.value = 'ready'
    await nextTick()
    expect(out.populated.value).toBe(true)
    expect(lifecycle.groups.at(-1)).toBe('workspace:7')
    w.unmount()
  })

  it('stays populated while a reconnect catches the group up', async () => {
    lifecycle.load.value = 'ready'
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.populated.value).toBe(true)
    lifecycle.load.value = 'reconnecting'
    await nextTick()
    expect(out.populated.value).toBe(true)
    expect(out.failed.value).toBe(false)
    w.unmount()
  })

  it('reads a subscribe that returned at once without catching up as loading, not failed', async () => {
    // A group already in the pool, or a fetch deferred until hydration:
    // subscribe() resolves while the bootstrap is still to come.
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.ready.value).toBe(true)
    expect(out.populated.value).toBe(false)
    expect(out.failed.value).toBe(false)
    w.unmount()
  })

  it('reports a group whose snapshot failed as failed, until a retry loads it', async () => {
    const { w, out } = mountIt()
    await flushPromises()
    lifecycle.load.value = 'failed'
    await nextTick()
    expect(out.failed.value).toBe(true)
    expect(out.populated.value).toBe(false)
    out.retry()
    expect(lifecycle.retrySyncLoad).toHaveBeenCalledTimes(1)
    lifecycle.load.value = 'ready'
    await nextTick()
    expect(out.failed.value).toBe(false)
    expect(out.populated.value).toBe(true)
    w.unmount()
  })

  it('reads the load state of the workspace it moves to', async () => {
    const { w, out } = mountIt()
    await flushPromises()
    workspaceId.value = 8
    await flushPromises()
    void out.failed.value
    const moved = lifecycle.groups.at(-1)
    workspaceId.value = 7
    await flushPromises()
    expect(lifecycle.subscribe).toHaveBeenCalledWith('workspace:8')
    expect(moved).toBe('workspace:8')
    w.unmount()
  })

  it('is not failed while the subscribe is still running', async () => {
    let finish: () => void = () => {}
    lifecycle.subscribe.mockImplementationOnce(() => new Promise<void>((resolve) => (finish = resolve)))
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.ready.value).toBe(false)
    expect(out.failed.value).toBe(false)
    finish()
    await flushPromises()
    w.unmount()
  })

  it('waits on a subscribe another view started, rather than reading it as failed', async () => {
    let finish: () => void = () => {}
    lifecycle.subscribe.mockImplementationOnce(() => new Promise<void>((resolve) => (finish = resolve)))
    // The second call would return at once, as subscribe() does for a group
    // already subscribed.
    const first = mountIt()
    const second = mountIt()
    await flushPromises()
    expect(second.out.ready.value).toBe(false)
    expect(second.out.failed.value).toBe(false)
    lifecycle.load.value = 'ready'
    finish()
    await flushPromises()
    expect(second.out.ready.value).toBe(true)
    expect(second.out.failed.value).toBe(false)
    first.w.unmount()
    second.w.unmount()
  })

  it('loads alongside the bootstrap rather than after it', async () => {
    let finish: () => void = () => {}
    lifecycle.subscribe.mockImplementationOnce(() => new Promise<void>((resolve) => (finish = resolve)))
    const alongside = vi.fn()
    const C = defineComponent({
      setup() {
        useWorkspaceGroupSubscription(alongside)
        return () => h('div')
      },
    })
    const w = mount(C)
    await nextTick()
    expect(alongside).toHaveBeenCalledWith(7)
    finish()
    await flushPromises()
    w.unmount()
  })

  it('still runs the follow-up load when the subscribe rejects', async () => {
    lifecycle.subscribe.mockImplementationOnce(async () => {
      throw new Error('offline')
    })
    const after = vi.fn()
    let out!: ReturnType<typeof useWorkspaceGroupSubscription>
    const C = defineComponent({
      setup() {
        out = useWorkspaceGroupSubscription(after)
        return () => h('div')
      },
    })
    const w = mount(C)
    await flushPromises()
    expect(after).toHaveBeenCalledWith(7)
    expect(out.ready.value).toBe(true)
    w.unmount()
  })

  it('is populated once the group is brought current', async () => {
    lifecycle.load.value = 'ready'
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.ready.value).toBe(true)
    expect(out.populated.value).toBe(true)
    w.unmount()
  })
})
