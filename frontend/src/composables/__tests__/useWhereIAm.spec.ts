import { afterEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

// "Use where I am" (E18): a phone only, once, and the position goes to the
// caller alone. Not offered where it could only fail.

const runtime = vi.hoisted(() => ({ tauri: false }))
vi.mock('@/platform', () => ({ isTauriRuntime: () => runtime.tauri }))

import { canAskPosition, useWhereIAm } from '@/composables/useWhereIAm'

type Ok = (p: { coords: { latitude: number; longitude: number } }) => void

function geolocation(run: (ok: Ok, fail: () => void) => void) {
  const getCurrentPosition = vi.fn((ok: Ok, fail: () => void) => run(ok, fail))
  Object.defineProperty(navigator, 'geolocation', { value: { getCurrentPosition }, configurable: true })
  return getCurrentPosition
}

afterEach(() => {
  runtime.tauri = false
  Reflect.deleteProperty(navigator, 'geolocation')
  Reflect.deleteProperty(document, 'featurePolicy')
})

describe('useWhereIAm', () => {
  it('is offered on a phone that can say where it is, and nowhere else', () => {
    geolocation(() => {})
    const phone = ref(true)
    const where = useWhereIAm(phone, () => {})
    expect(where.available.value).toBe(true)
    phone.value = false
    expect(where.available.value).toBe(false)
  })

  it('is not offered in the native app, or on a page the server doesn’t let ask', () => {
    geolocation(() => {})
    runtime.tauri = true
    expect(canAskPosition()).toBe(false)
    runtime.tauri = false
    Object.defineProperty(document, 'featurePolicy', { value: { allowsFeature: () => false }, configurable: true })
    expect(canAskPosition()).toBe(false)
  })

  it('asks once and hands the position to the caller alone', () => {
    const ask = geolocation((ok) => ok({ coords: { latitude: -37.81, longitude: 144.96 } }))
    const found = vi.fn()
    const where = useWhereIAm(true, found)
    where.locate()
    expect(ask).toHaveBeenCalledTimes(1)
    expect(ask.mock.calls[0][2]).toMatchObject({ maximumAge: 0 })
    expect(found).toHaveBeenCalledWith({ lat: -37.81, lon: 144.96 })
    expect(where.failed.value).toBe(false)
    // Nothing is kept on the device.
    expect(JSON.stringify({ ...localStorage })).not.toContain('-37.81')
  })

  it('says so when the device can’t answer, until the step is left', () => {
    geolocation((_ok, fail) => fail())
    const where = useWhereIAm(true, vi.fn())
    where.locate()
    expect(where.failed.value).toBe(true)
    where.reset()
    expect(where.failed.value).toBe(false)
  })
})
