import { describe, expect, it } from 'vitest'
import { floatingFrom } from '../popoverAnchor'

describe('a rect anchor', () => {
  it('is measured again each time, and keeps its height', () => {
    let top = 100
    const el = document.createElement('div')
    const { reference } = floatingFrom(
      { type: 'rect', rect: () => new DOMRect(40, top, 0, 18), contextElement: () => el },
      'bottom-start',
    )
    expect(reference.getBoundingClientRect()).toMatchObject({ x: 40, y: 100, height: 18 })
    top = 60
    expect(reference.getBoundingClientRect().y).toBe(60)
    expect(reference.contextElement).toBe(el)
  })

  it('has a rect even when there is nothing to point at', () => {
    const { reference } = floatingFrom(
      { type: 'rect', rect: () => null, contextElement: () => null },
      'bottom-start',
    )
    expect(reference.getBoundingClientRect()).toMatchObject({ x: 0, y: 0 })
    expect(reference.contextElement).toBeUndefined()
  })
})
