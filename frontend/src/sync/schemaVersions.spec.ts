/**
 * A cache written before user, ticket and comment rows changed shape (user
 * history by key, `created_via` without the sender) is never read as
 * current. Its rows are dropped when the cache is read, and a launch can't
 * take the warm path over it, so the next launch takes a full snapshot.
 */
import { describe, expect, it } from 'vitest'
import { loadModels, type IdbHandle, type ModelRow } from './idb'
import { MODEL_VERSIONS_TAG, SCHEMA_VERSIONS } from './schemaVersions'

/** The versions a client cached under before the change. */
const BEFORE = { ...SCHEMA_VERSIONS, ticket: 2, comment: 1, user: 2 }

function row(aggregate: string, id: number, schema_version: number): ModelRow {
  return {
    aggregate: aggregate as ModelRow['aggregate'],
    id: String(id),
    schema_version,
    data: { id },
    owners: ['workspace'],
  }
}

/** An IndexedDB handle over `rows`, recording deletes. */
function handleOver(rows: ModelRow[], deleted: unknown[]): IdbHandle {
  const tx: { oncomplete?: () => void; objectStore: () => unknown } = {
    objectStore: () => ({
      getAll: () => {
        const req: { result?: unknown; onsuccess?: () => void } = {}
        queueMicrotask(() => {
          req.result = rows
          req.onsuccess?.()
          queueMicrotask(() => tx.oncomplete?.())
        })
        return req
      },
      delete: (key: unknown) => void deleted.push(key),
    }),
  }
  return { db: { transaction: () => tx }, name: 'test' } as unknown as IdbHandle
}

describe('a cache from before history was stored by key', () => {
  it('loses its user, ticket and comment rows when it is read', async () => {
    const deleted: unknown[] = []
    const kept = await loadModels(
      handleOver(
        [
          row('user', 1, BEFORE.user),
          row('ticket', 2, BEFORE.ticket),
          row('comment', 3, BEFORE.comment),
          row('project', 4, SCHEMA_VERSIONS.project!),
          row('user', 5, SCHEMA_VERSIONS.user!),
        ],
        deleted,
      ),
      SCHEMA_VERSIONS,
    )
    expect(kept.map((r) => `${r.aggregate}:${r.id}`)).toEqual(['project:4', 'user:5'])
    expect(deleted).toEqual([
      ['user', '1'],
      ['ticket', '2'],
      ['comment', '3'],
    ])
  })

  it('is not warm: its versions tag differs, so the launch takes a full snapshot', () => {
    expect(SCHEMA_VERSIONS.user).toBeGreaterThan(BEFORE.user)
    expect(JSON.stringify(BEFORE)).not.toBe(MODEL_VERSIONS_TAG)
  })
})
