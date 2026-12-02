import { afterEach, describe, expect, it } from 'vitest'
import {
  FEATURE_DEFAULTS,
  applyWorkspaceFeatures,
  resetWorkspaceFeatures,
  useWorkspaceFeatures,
} from '@/composables/useWorkspaceFeatures'

afterEach(() => resetWorkspaceFeatures())

describe('useWorkspaceFeatures', () => {
  it('starts on the server defaults, costs tucked away', () => {
    const f = useWorkspaceFeatures()
    expect(f.features.value).toEqual(FEATURE_DEFAULTS)
    expect(f.isTucked('costs')).toBe(true)
    expect(f.slaOn.value).toBe(true)
  })

  it('applies the map the meta or a delta carries', () => {
    applyWorkspaceFeatures({ sla: 'off', projects: 'tucked' })
    const f = useWorkspaceFeatures()
    expect(f.isOff('sla')).toBe(true)
    expect(f.slaOn.value).toBe(false)
    expect(f.isTucked('projects')).toBe(true)
    expect(f.isShown('assets')).toBe(true)
  })

  it('keeps the map when a delta carries none, and ignores values it does not know', () => {
    applyWorkspaceFeatures({ sla: 'off' })
    applyWorkspaceFeatures(undefined)
    const f = useWorkspaceFeatures()
    expect(f.isOff('sla')).toBe(true)
    applyWorkspaceFeatures({ sla: 'sideways', later: 'shown' })
    expect(f.stateOf('sla')).toBe('shown')
    expect(Object.keys(f.features.value)).not.toContain('later')
  })

  it('keeps the map off unless the server offers it, and shows places by default', () => {
    // A server with location off sends no `maps`.
    applyWorkspaceFeatures({ sla: 'shown', projects: 'shown' })
    const f = useWorkspaceFeatures()
    expect(f.isOff('maps')).toBe(true)
    expect(f.isShown('places')).toBe(true)

    applyWorkspaceFeatures({ places: 'tucked' })
    expect(f.isOff('maps')).toBe(true)
    expect(f.isTucked('places')).toBe(true)

    applyWorkspaceFeatures({ maps: 'shown', places: 'shown' })
    expect(f.isShown('maps')).toBe(true)
    expect(f.isShown('places')).toBe(true)
  })

  it('swaps the map only when a state changes', () => {
    const f = useWorkspaceFeatures()
    applyWorkspaceFeatures({ sla: 'off' })
    const first = f.features.value
    applyWorkspaceFeatures({ sla: 'off' })
    expect(f.features.value).toBe(first)
  })
})
