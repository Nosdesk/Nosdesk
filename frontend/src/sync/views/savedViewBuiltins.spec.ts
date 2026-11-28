import { describe, expect, it } from 'vitest'
import { readdirSync, readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { BUILTIN_VIEWS } from '@nosdesk/core/sync/views/builtinViews'
import { LEGACY_FILTERS, savedViewBase } from '@nosdesk/core/sync/views/savedViewBase'

// Saved copies of a built-in view are rewritten on the server by migrations
// named `*_saved_view_builtin_*`, each a table of old filter -> built-in. A
// built-in's filter can't change without a new one, or saved copies made
// before the change keep the old filter on every client that evaluates the
// stored predicate (an app older than the reference).

interface Row {
  migration: string
  oldPredicate: unknown
  oldQuick: unknown
  shapeIs: string | null
  shapeNot: string | null
  baseView: string
  predicate: unknown
  quick: unknown
}

const MIGRATIONS = resolve(__dirname, '../../../../backend/migrations')
const ROW =
  /^\s*\('(.+?)'::jsonb, '(.+?)'::jsonb, (NULL|'[\w-]+')::text, (NULL|'[\w-]+')::text, '([\w-]+)', '(.+?)'::jsonb, '(.+?)'::jsonb\),?$/

function rows(): Row[] {
  const out: Row[] = []
  for (const dir of readdirSync(MIGRATIONS).filter((d) => d.includes('_saved_view_builtin_')).sort()) {
    for (const line of readFileSync(join(MIGRATIONS, dir, 'up.sql'), 'utf8').split('\n')) {
      const m = ROW.exec(line)
      if (!m) continue
      const text = (v: string) => (v === 'NULL' ? null : v.slice(1, -1))
      out.push({
        migration: dir,
        oldPredicate: JSON.parse(m[1]),
        oldQuick: JSON.parse(m[2]),
        shapeIs: text(m[3]),
        shapeNot: text(m[4]),
        baseView: m[5],
        predicate: JSON.parse(m[6]),
        quick: JSON.parse(m[7]),
      })
    }
  }
  return out
}

const shapeFits = (row: Row, type: string) =>
  (row.shapeIs == null || row.shapeIs === type) && (row.shapeNot == null || row.shapeNot !== type)

describe('saved copies of the built-in views', () => {
  const all = rows()

  it('are rewritten by at least one migration', () => {
    expect(all.length).toBeGreaterThan(0)
  })

  it("follow each built-in's current filter in the latest migration", () => {
    for (const view of BUILTIN_VIEWS) {
      const latest = all.filter((r) => r.baseView === view.id && shapeFits(r, view.shape.type)).at(-1)
      expect(latest, `no migration rewrites saved copies of ${view.id}`).toBeDefined()
      // A failure here: the built-in's filter changed. Add its old filter to
      // LEGACY_FILTERS and a new *_saved_view_builtin_* migration with rows
      // for the old filter and the current one.
      expect({ predicate: latest!.predicate, quick: latest!.quick }, view.id).toEqual({
        predicate: view.filter.predicate,
        quick: view.filter.quick_filters,
      })
    }
  })

  it('have every old filter the client recognises rewritten on the server too', () => {
    for (const legacy of LEGACY_FILTERS) {
      const found = all.some(
        (r) =>
          r.baseView === legacy.view
          && JSON.stringify(r.oldPredicate) === JSON.stringify(legacy.predicate)
          && JSON.stringify(r.oldQuick) === JSON.stringify(legacy.quick),
      )
      expect(found, `${legacy.view}: ${JSON.stringify(legacy.predicate)}`).toBe(true)
    }
  })

  it('resolve to the same built-in on the client as on the server', () => {
    for (const r of all) {
      // A row for one shape, or for any shape but one: a list stands for those.
      const type = r.shapeIs ?? 'list'
      const filter = { predicate: r.oldPredicate, quick_filters: r.oldQuick } as never
      expect(savedViewBase(filter, { type } as never)?.id, JSON.stringify(r)).toBe(r.baseView)
    }
  })
})
