import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { defineComponent, h, nextTick, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'

const lifecycle = vi.hoisted(() => ({
  subscribe: vi.fn(async () => {}),
  caughtUp: { value: false },
}))
vi.mock('@/sync/lifecycle', async () => {
  const { ref } = await import('vue')
  const r = ref(false)
  lifecycle.caughtUp = r
  return { subscribe: lifecycle.subscribe, caughtUp: r }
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
  lifecycle.caughtUp.value = false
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
    lifecycle.caughtUp.value = true
    await nextTick()
    expect(out.populated.value).toBe(true)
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

  it('reports a rejected subscribe as failed, until the pool catches up', async () => {
    lifecycle.subscribe.mockImplementationOnce(async () => {
      throw new Error('offline')
    })
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.failed.value).toBe(true)
    lifecycle.caughtUp.value = true
    await nextTick()
    expect(out.failed.value).toBe(false)
    w.unmount()
  })

  it('clears a failure when the kept-alive view moves to another workspace', async () => {
    lifecycle.subscribe.mockImplementationOnce(async () => {
      throw new Error('offline')
    })
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.failed.value).toBe(true)
    workspaceId.value = 8
    await flushPromises()
    expect(lifecycle.subscribe).toHaveBeenLastCalledWith('workspace:8')
    expect(out.failed.value).toBe(false)
    expect(out.populated.value).toBe(false)
    workspaceId.value = 7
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
    lifecycle.caughtUp.value = true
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
    expect(out.failed.value).toBe(true)
    w.unmount()
  })

  it('is populated once the pool is caught up', async () => {
    lifecycle.caughtUp.value = true
    const { w, out } = mountIt()
    await flushPromises()
    expect(out.ready.value).toBe(true)
    expect(out.populated.value).toBe(true)
    w.unmount()
  })
})
