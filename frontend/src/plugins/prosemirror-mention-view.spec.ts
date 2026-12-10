import { afterEach, describe, expect, it } from 'vitest'
import * as pool from '@nosdesk/core/sync/pool'
import { enhanceMentions, mentionDisplay } from './prosemirror-mention-view'

const UUID = '0192aaaa-0000-7000-8000-000000000001'

afterEach(() => pool.reset())

describe('mentionDisplay', () => {
  it('names the person from the pool, over what an older mention stored', () => {
    pool.upsert('user', UUID, { uuid: UUID, name: 'Alex Now', avatar_thumb: '/t.webp' })
    expect(mentionDisplay(UUID, 'Alex Then', '/old.png')).toEqual({
      name: 'Alex Now',
      avatarUrl: '/t.webp',
    })
  })

  it('shows an erased person as erased, with no photo', () => {
    pool.upsert('user', UUID, { uuid: UUID, name: '', erased_at: '2026-12-09T00:00:00Z' })
    expect(mentionDisplay(UUID, 'Alex Then', '/old.png')).toEqual({
      name: 'Erased person',
      avatarUrl: null,
    })
  })

  it('falls back to what an older mention stored for someone the pool lacks', () => {
    expect(mentionDisplay(UUID, 'Alex Then', null)).toEqual({ name: 'Alex Then', avatarUrl: null })
  })

  it('reads "Someone" for a person the pool lacks and the mention never named', () => {
    expect(mentionDisplay(UUID, null, null)).toEqual({ name: 'Someone', avatarUrl: null })
  })

  it('renders a key-only span for someone the pool lacks without failing', () => {
    const container = document.createElement('div')
    container.innerHTML = `<p><span data-mention="true" data-uuid="${UUID}" class="mention-chip"></span> hi</p>`
    enhanceMentions(container)
    expect(container.querySelector('.mention-name')?.textContent).toBe('Someone')
  })
})

describe('enhanceMentions', () => {
  it('renders a key-only span with the name from the pool', () => {
    pool.upsert('user', UUID, { uuid: UUID, name: 'Alex Now' })
    const container = document.createElement('div')
    container.innerHTML = `<p><span data-mention="true" data-uuid="${UUID}" class="mention-chip"></span> hi</p>`
    enhanceMentions(container)
    expect(container.querySelector('.mention-name')?.textContent).toBe('Alex Now')
  })

  it('reads the name the server filled in when the pool lacks the person (the portal)', () => {
    const container = document.createElement('div')
    container.innerHTML = `<p><span data-mention="true" data-uuid="${UUID}" class="mention-chip">@Ada Current</span> hi</p>`
    enhanceMentions(container)
    expect(container.querySelector('.mention-name')?.textContent).toBe('Ada Current')
    expect(container.querySelector('.mention-avatar')?.textContent).not.toBe('?')
  })
})
