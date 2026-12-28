import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, reactive } from 'vue'
import { mount } from '@vue/test-utils'

// A settings link lands on its row: it waits for the row to draw, scrolls to
// it, marks it for a moment and moves focus there.

const route = vi.hoisted(() => ({ hash: '' }))
vi.mock('vue-router', async () => {
  const { reactive } = await import('vue')
  const r = reactive(route)
  return { useRoute: () => r, __route: r }
})

import {
  SETTING_TARGET_CLASS,
  findSettingAnchor,
  useSettingTarget,
  waitForSettingAnchor,
} from '../useSettingTarget'

function row(anchor: string, asId = false): HTMLElement {
  const el = document.createElement('div')
  if (asId) el.id = anchor
  else el.setAttribute('data-setting-anchor', anchor)
  el.scrollIntoView = vi.fn()
  document.body.appendChild(el)
  return el
}

beforeEach(() => {
  document.body.innerHTML = ''
})
afterEach(() => {
  vi.useRealTimers()
})

describe('findSettingAnchor', () => {
  it('finds a row by its anchor, or Setup section by its id', () => {
    const a = row('regional-currency')
    const b = row('setup-email', true)
    expect(findSettingAnchor('regional-currency')).toBe(a)
    expect(findSettingAnchor('setup-email')).toBe(b)
    expect(findSettingAnchor('nope')).toBeNull()
  })
})

describe('waitForSettingAnchor', () => {
  it('waits for a row that draws after its data', async () => {
    const found = waitForSettingAnchor('regional-currency', 1000)
    await Promise.resolve()
    const el = row('regional-currency')
    expect(await found).toBe(el)
  })

  it('gives up on a row that never draws', async () => {
    vi.useFakeTimers()
    const found = waitForSettingAnchor('never', 500)
    vi.advanceTimersByTime(600)
    expect(await found).toBeNull()
  })
})

describe('useSettingTarget', () => {
  it('scrolls to the row in the hash, marks it, focuses it, then unmarks it', async () => {
    vi.useFakeTimers()
    const { __route } = (await import('vue-router')) as unknown as { __route: { hash: string } }
    const el = row('appearance-theme')
    __route.hash = '#appearance-theme'
    const Host = defineComponent({ setup: () => (useSettingTarget(), () => h('div')) })
    mount(Host, { attachTo: document.body })
    await nextTick()
    await Promise.resolve()
    expect(el.scrollIntoView).toHaveBeenCalled()
    expect(el.classList.contains(SETTING_TARGET_CLASS)).toBe(true)
    expect(el.getAttribute('tabindex')).toBe('-1')
    expect(document.activeElement).toBe(el)
    vi.advanceTimersByTime(3000)
    expect(el.classList.contains(SETTING_TARGET_CLASS)).toBe(false)
  })

  it('moves to another row on the same page when the hash changes', async () => {
    const { __route } = (await import('vue-router')) as unknown as { __route: { hash: string } }
    const first = row('security-password')
    const second = row('security-sessions')
    __route.hash = '#security-password'
    const Host = defineComponent({ setup: () => (useSettingTarget(), () => h('div')) })
    mount(Host, { attachTo: document.body })
    await nextTick()
    await Promise.resolve()
    expect(first.classList.contains(SETTING_TARGET_CLASS)).toBe(true)
    __route.hash = '#security-sessions'
    await nextTick()
    await Promise.resolve()
    expect(first.classList.contains(SETTING_TARGET_CLASS)).toBe(false)
    expect(second.classList.contains(SETTING_TARGET_CLASS)).toBe(true)
  })
})

void reactive
