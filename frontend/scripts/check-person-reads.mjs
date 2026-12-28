#!/usr/bin/env node
/**
 * People are read from the sync pool in one place.
 *
 * A person's pool row isn't ready to show: an erased person's has an empty
 * name. `@nosdesk/core/sync/people` (`usePerson`, `readPerson`) settles what
 * to call them; a screen that read the row itself showed an erased
 * requester's ticket as having nobody on it. This refuses
 * `pool.get('user', …)`, `useReference('user', …)`, `useEntity('user', …)`,
 * `useAggregate('user')` and `pool.iterate('user')` anywhere else in the app
 * or the core package. Whether a person is there at all (`pool.has`) and
 * writing the row (`pool.upsert`) are fine.
 *
 * Runs in the frontend `lint` script, alongside the other guards.
 */
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'

const repo = join(fileURLToPath(new URL('.', import.meta.url)), '..', '..')
const ROOTS = ['frontend/src', 'packages/core/src']
const THE_ONE = 'packages/core/src/sync/people.ts'
/** Reads that aren't about who someone is, each with its reason. */
const NOT_A_PERSON = {
  'frontend/src/stores/dashboardLayout.ts': "the signed-in person's own saved dashboard layout",
}
const RAW_READ = /\b(?:(?:pool|syncPool)\.(?:get|iterate)|useReference|useEntity|useAggregate)\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\(\s*(['"])user\1/g

function* sources(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name)
    if (statSync(path).isDirectory()) {
      if (name !== '__tests__' && name !== 'node_modules') yield* sources(path)
    } else if (/\.(?:ts|vue)$/.test(name) && !/\.(?:spec|test)\.ts$/.test(name)) yield path
  }
}

const failures = []
for (const root of ROOTS) {
  for (const file of sources(join(repo, root))) {
    const path = relative(repo, file)
    if (path === THE_ONE || path in NOT_A_PERSON) continue
    const text = readFileSync(file, 'utf8')
    for (const m of text.matchAll(RAW_READ)) {
      const line = text.slice(0, m.index).split('\n').length
      // Prose about the call, not a call.
      if (/^\s*(?:\*|\/\/)/.test(text.split('\n')[line - 1])) continue
      failures.push(`${path}:${line}`)
    }
  }
}
if (failures.length > 0) {
  console.error('Read people through @nosdesk/core/sync/people (usePerson, readPerson), not the raw pool row:\n')
  for (const f of failures) console.error(`  ${f}`)
  process.exit(1)
}
console.log('check-person-reads: ok')
