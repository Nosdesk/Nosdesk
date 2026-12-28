import { afterEach, describe, expect, it } from 'vitest'
import { focusSettingsSearchOnSlash } from './useSettingsSearch'

/** A settings search input; jsdom lays nothing out, so `shown` stands in for
 *  being on screen. */
function searchInput(shown: boolean): HTMLInputElement {
  const input = document.createElement('input')
  input.setAttribute('data-settings-search', '')
  input.getClientRects = () => (shown ? [new DOMRect(0, 0, 100, 20)] : []) as unknown as DOMRectList
  document.body.appendChild(input)
  return input
}

function slash(target: EventTarget = document.body, init: KeyboardEventInit = {}): KeyboardEvent {
  const event = new KeyboardEvent('keydown', { key: '/', cancelable: true, bubbles: true, ...init })
  Object.defineProperty(event, 'target', { value: target })
  return event
}

afterEach(() => {
  document.body.innerHTML = ''
})

describe('the / shortcut', () => {
  it('focuses the first settings search on screen', () => {
    searchInput(false)
    const shown = searchInput(true)
    const event = slash()
    expect(focusSettingsSearchOnSlash(event)).toBe(true)
    expect(document.activeElement).toBe(shown)
    expect(event.defaultPrevented).toBe(true)
  })

  it('leaves a / typed into a field alone', () => {
    searchInput(true)
    const field = document.createElement('textarea')
    document.body.appendChild(field)
    const event = slash(field)
    expect(focusSettingsSearchOnSlash(event)).toBe(false)
    expect(event.defaultPrevented).toBe(false)
  })

  it('leaves other keys, a / with a modifier and one already handled alone', () => {
    searchInput(true)
    expect(focusSettingsSearchOnSlash(slash(document.body, { key: 'a' }))).toBe(false)
    expect(focusSettingsSearchOnSlash(slash(document.body, { metaKey: true }))).toBe(false)
    const handled = slash()
    handled.preventDefault()
    expect(focusSettingsSearchOnSlash(handled)).toBe(false)
  })

  it('does nothing where no settings search is on screen', () => {
    searchInput(false)
    expect(focusSettingsSearchOnSlash(slash())).toBe(false)
  })
})
