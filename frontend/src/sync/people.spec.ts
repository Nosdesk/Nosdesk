import { afterEach, describe, expect, it } from 'vitest'
import * as pool from '@nosdesk/core/sync/pool'
import { readPerson, usePerson } from '@nosdesk/core/sync/people'
import { isErased } from '@nosdesk/core/utils/personName'

const ID = 'p-1'
afterEach(() => pool.remove('user', ID))

describe('reading a person from the pool', () => {
  it('names an erased person, without their photo, and still says they were erased', () => {
    pool.upsert('user', ID, { uuid: ID, name: '', erased_at: '2026-12-01T00:00:00Z', avatar_url: '/old.png' })
    const person = readPerson(ID)!
    expect(person.name).toBe('Erased person')
    expect(person.avatar_url).toBeNull()
    expect(isErased(person)).toBe(true)
  })

  it('follows the row as it changes', () => {
    pool.upsert('user', ID, { uuid: ID, name: 'Ella Martin' })
    const person = usePerson(ID)
    expect(person.value?.name).toBe('Ella Martin')
    pool.upsert('user', ID, { uuid: ID, name: '', erased_at: '2026-12-01T00:00:00Z' })
    expect(person.value?.name).toBe('Erased person')
  })

  it("doesn't call someone it can't find erased", () => {
    expect(readPerson('nobody')).toBeNull()
    expect(readPerson(null)).toBeNull()
  })
})
