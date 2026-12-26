#!/usr/bin/env node
/**
 * A space at the edge of an element, beside an interpolation, is not there.
 *
 *   <span>{{ t('managing-for') }} </span><span>{{ name }}</span>
 *
 * reads as though a space separates the two, but Vue's template compiler
 * drops a whitespace-only text node that is an element's first or last child,
 * so the page shows "Managing settings forElla Martin". Nothing warns, and
 * the source looks right.
 *
 * Usually the space joins two halves of a sentence. Make that one message
 * with placeables, and let `<i18n path>` slot the styled parts in: the words'
 * order and the spaces are then the translation's. For a separate aside,
 * put the space outside the element (`{{ name }} <span>…</span>`), where Vue
 * keeps it, or use a margin.
 *
 * Reads the template with Vue's own parser. A line break is layout, not an
 * intended space, and is left alone.
 *
 * Runs in the frontend `lint` script, alongside the other guards.
 */
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { parse } from 'vue/compiler-sfc'

const root = join(import.meta.dirname, '..')
const ELEMENT = 1
const INTERPOLATION = 5

/** Edge spaces Vue drops from `source`, as `{ line, text }`. */
export function droppedEdgeSpaces(source) {
  const { descriptor } = parse(source, { sourceMap: false })
  const found = []
  const visit = (node) => {
    const kids = node.children ?? []
    // The parser has already dropped the space from the tree, so look in the
    // source between the element's own tags and the interpolation.
    if (node.type === ELEMENT && kids.length > 0) {
      const first = kids[0]
      const last = kids.at(-1)
      const before = source.slice(node.loc.start.offset, first.loc.start.offset)
      const after = source.slice(last.loc.end.offset, node.loc.end.offset)
      if (first.type === INTERPOLATION && />[ \t]+$/.test(before)) found.push(first)
      else if (last.type === INTERPOLATION && /^[ \t]+<\//.test(after)) found.push(last)
    }
    kids.forEach(visit)
  }
  if (descriptor.template?.ast) visit(descriptor.template.ast)
  return found.map((n) => ({ line: n.loc.start.line, text: n.loc.source }))
}

function* vueFiles(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name)
    if (statSync(path).isDirectory()) yield* vueFiles(path)
    else if (name.endsWith('.vue')) yield path
  }
}

if (process.argv[1] === import.meta.filename) {
  const failures = []
  for (const file of vueFiles(join(root, 'src'))) {
    for (const { line, text } of droppedEdgeSpaces(readFileSync(file, 'utf8'))) {
      failures.push(`${relative(root, file)}:${line}: the space beside ${text} is dropped`)
    }
  }
  if (failures.length > 0) {
    console.error('Vue drops these spaces, so the words run together (see scripts/check-edge-spaces.mjs):\n')
    for (const f of failures) console.error(`  ${f}`)
    process.exit(1)
  }
  console.log('check-edge-spaces: ok')
}
