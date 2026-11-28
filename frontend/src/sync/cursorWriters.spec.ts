// @vitest-environment node
/**
 * Lint: the sync cursor has exactly the writers it is meant to have.
 *
 * The cursor says "the pool holds every event up to here", and only a delta
 * response or a snapshot's end can say that. Hydrate seeds it from the cache,
 * a resync's forgetting clears the cached copy. A live SSE frame must never
 * move it: after a gap in the stream its "now" is past events this pool never
 * received, and a delta from there skips them for good. Each writer added
 * here is that decision taken again, in review.
 */
import { readdirSync, readFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'

const FRONTEND = fileURLToPath(new URL('../..', import.meta.url))
const ROOTS = [join(FRONTEND, 'src'), join(FRONTEND, '..', 'packages', 'core', 'src')]

/** A cursor write: in-memory (`pool.setCursor`) or cached (`idb.setLast*`). */
const WRITE = /\b(setCursor|setLastXid8|setLastSyncId)\s*\(/g
/** Where each kind may be written, as `file: enclosing function`. */
const ALLOWED: Record<string, string[]> = {
  setCursor: [
    'frontend/src/sync/lifecycle.ts: hydrate',
    'frontend/src/sync/lifecycle.ts: pullDelta',
    'frontend/src/sync/lifecycle.ts: readBootstrap',
  ],
  setLastXid8: [
    'frontend/src/sync/lifecycle.ts: forgetSnapshots',
    'frontend/src/sync/lifecycle.ts: pullDelta',
    'frontend/src/sync/lifecycle.ts: readBootstrap',
  ],
  setLastSyncId: [
    'frontend/src/sync/lifecycle.ts: forgetSnapshots',
    'frontend/src/sync/lifecycle.ts: pullDelta',
    'frontend/src/sync/lifecycle.ts: readBootstrap',
  ],
}

const FUNCTION = /^(?:export\s+)?(?:async\s+)?function\s+(\w+)/

function sources(): string[] {
  const files: string[] = []
  for (const root of ROOTS) {
    for (const entry of readdirSync(root, { recursive: true }) as string[]) {
      if (!/\.(ts|vue)$/.test(entry)) continue
      if (/\.(spec|test)\.ts$/.test(entry) || entry.includes('__tests__')) continue
      files.push(join(root, entry))
    }
  }
  return files
}

/** Every cursor write in the sources, by kind, as `file: enclosing function`. */
function writers(): Record<string, string[]> {
  const found: Record<string, string[]> = { setCursor: [], setLastXid8: [], setLastSyncId: [] }
  for (const file of sources()) {
    const lines = readFileSync(file, 'utf8').split('\n')
    let fn = '(top level)'
    for (const line of lines) {
      const named = FUNCTION.exec(line)
      if (named) fn = named[1]
      // The definitions themselves.
      if (named && Object.hasOwn(found, named[1])) continue
      const code = line.replace(/\/\/.*$/, '')
      if (/^\s*\*/.test(code)) continue
      for (const m of code.matchAll(WRITE)) {
        found[m[1]].push(`${relative(join(FRONTEND, '..'), file)}: ${fn}`)
      }
    }
  }
  for (const kind of Object.keys(found)) found[kind] = [...new Set(found[kind])].sort()
  return found
}

describe('the sync cursor', () => {
  it('is written only by hydrate, a delta, a snapshot end and a resync', () => {
    expect(writers()).toEqual(ALLOWED)
  })

  it('is never written on the live frame path', () => {
    const apply = readFileSync(join(FRONTEND, 'src', 'sync', 'apply.ts'), 'utf8')
    expect(apply).not.toMatch(/\b(setCursor|setLastXid8|setLastSyncId)\s*\(/)
  })
})
