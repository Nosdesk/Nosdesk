import { describe, expect, it } from 'vitest'
import { createRouter, createWebHistory } from 'vue-router'
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative, resolve } from 'node:path'
import {
  canonicalTicketListEntry,
  parseTicketListQuery,
  ticketListHref,
  ticketListLink,
  ticketListQuery,
} from '@/utils/ticketListLink'
import { buildDashboardTicketDrillDown } from '@/utils/dashboardTicketDrillDown'

describe('ticketListLink', () => {
  it('always names a view and serialises the chips', () => {
    expect(ticketListLink({ view: 'unassigned' })).toEqual({ path: '/tickets', query: { view: 'unassigned' } })
    expect(
      ticketListQuery({
        view: 'all-active',
        chips: { text: ' printer ', status: [3, 1], assignee: ['', 'u1'], sla: ['breached'] },
      }),
    ).toEqual({ view: 'all-active', q: 'printer', status: '3,1', assignee: 'unassigned,u1', sla: 'breached' })
    expect(ticketListHref({ view: 'all-active', chips: { sla: ['at-risk'] } })).toBe(
      '/tickets?view=all-active&sla=at-risk',
    )
  })

  it('reads back what it writes', () => {
    const chips = { text: 'vpn', status: [7], priority: ['high' as const], assignee: [''], requester: ['r1'], sla: ['paused' as const], cycle: [2] }
    const parsed = parseTicketListQuery(ticketListQuery({ view: 'all-tickets', chips }))
    expect(parsed.view).toBe('all-tickets')
    expect(parsed.chips).toEqual(chips)
  })

  it('carries a drill-down window only on a drill-down view', () => {
    const window = { from: 'a', to: 'b' }
    expect(ticketListQuery({ view: 'all-active', window, scope: { doneOnly: true } })).toEqual({ view: 'all-active' })
    expect(buildDashboardTicketDrillDown('dashboard-resolved', window, { doneOnly: true, creditedTo: 'u' })).toEqual({
      path: '/tickets',
      query: { view: 'dashboard-resolved', from: 'a', to: 'b', outcome: 'done', credit: 'u' },
    })
  })

  it("reads an old link's `current` person as the signed-in user", () => {
    expect(parseTicketListQuery({ assignee: 'current' }, { currentUserUuid: 'me' }).canonical).toEqual({
      view: 'all-active',
      assignee: 'me',
    })
    expect(parseTicketListQuery({ requester: 'current' }, { currentUserUuid: 'me' }).chips.requester).toEqual(['me'])
    expect(parseTicketListQuery({ requester: 'current' }).canonical).toEqual({ view: 'my-open' })
  })

  it('fills in a missing view and drops what it does not know', () => {
    expect(parseTicketListQuery({}).canonical).toEqual({ view: 'my-open' })
    expect(parseTicketListQuery({ assignee: 'unassigned', status: 'open' }).canonical).toEqual({
      view: 'all-active',
      assignee: 'unassigned',
    })
    expect(parseTicketListQuery({ view: 'x', priority: 'urgent,nope', segment_value: 'y' }).canonical).toEqual({
      view: 'x',
      priority: 'urgent',
    })
  })
})

describe('tapping Tickets in the nav', () => {
  function navRouter() {
    const router = createRouter({
      history: createWebHistory(),
      routes: [
        { path: '/tickets', name: 'tickets', component: { render: () => null } },
        { path: '/inbox', name: 'inbox', component: { render: () => null } },
      ],
    })
    router.beforeEach(canonicalTicketListEntry)
    return router
  }

  it('while the list shows, opens the default view in place, with no history step', async () => {
    const router = navRouter()
    await router.push('/tickets?view=all-active&sla=breached')
    const before = window.history.length
    await router.push('/tickets')
    expect(router.currentRoute.value.query).toEqual({ view: 'my-open' })
    expect(window.history.length).toBe(before)
  })

  it('from another page, opens the default view as one history step', async () => {
    const router = navRouter()
    await router.push('/inbox')
    const before = window.history.length
    await router.push('/tickets')
    expect(router.currentRoute.value.query).toEqual({ view: 'my-open' })
    expect(window.history.length).toBe(before + 1)
  })
})

// Every link into the ticket list comes from the builder above. A literal
// `/tickets` path in app code is one that doesn't, unless it is listed
// here with the reason it isn't a link into the list.
describe('links into /tickets', () => {
  const repo = resolve(__dirname, '../../../..')
  const roots = ['frontend/src', 'packages/core/src', 'mobile/src']
  // A hand-made link into the list: a /tickets string or template, the
  // route by name, or the builder's path or query with a query made by hand.
  const HAND_MADE = [
    /(['"`])\/tickets(?=[?'"`])/,
    /\}\/tickets(?=[?`])/,
    /name:\s*['"]tickets['"]/,
    /TICKET_LIST_PATH\s*,\s*query:\s*\{/,
    /\.\.\.ticketListQuery\(/,
  ]
  const allowed: Array<{ file: RegExp; line: RegExp; why: string }> = [
    { file: /^frontend\/src\/portal\//, line: /./, why: 'the requester portal has its own /tickets' },
    { file: /^frontend\/src\/utils\/ticketListLink\.ts$/, line: /TICKET_LIST_PATH = /, why: 'the builder' },
    { file: /^frontend\/src\/router\/index\.ts$/, line: /^\s*(path|parent|name): '(\/)?tickets',$/, why: 'the route record' },
    { file: /^packages\/core\/src\/services\//, line: /(apiClient|publicApi)\.(get|post)/, why: 'API endpoints' },
  ]

  function files(dir: string): string[] {
    const out: string[] = []
    for (const name of readdirSync(dir)) {
      if (name === 'node_modules' || name === '__tests__') continue
      const path = join(dir, name)
      if (statSync(path).isDirectory()) out.push(...files(path))
      else if (/\.(ts|vue)$/.test(name) && !/\.(spec|test)\.ts$/.test(name)) out.push(path)
    }
    return out
  }

  it('catches each hand-made form', () => {
    const samples = [
      "router.push('/tickets?view=x')",
      'const href = `${base}/tickets`',
      "router.push({ name: 'tickets', query: { view: 'x' } })",
      "router.push({ path: TICKET_LIST_PATH, query: { sla: 'breached' } })",
      "router.push({ query: { ...ticketListQuery({ view: 'x' }), extra: '1' } })",
    ]
    for (const sample of samples) expect(HAND_MADE.some((p) => p.test(sample)), sample).toBe(true)
    expect(HAND_MADE.some((p) => p.test("ticketListLink({ view: 'x' })"))).toBe(false)
    expect(HAND_MADE.some((p) => p.test("{ path: TICKET_LIST_PATH, query: ticketListQuery({ view: 'x' }) }"))).toBe(false)
  })

  it('are all built by ticketListLink', () => {
    const offenders: string[] = []
    for (const root of roots) {
      let paths: string[]
      try {
        paths = files(join(repo, root))
      } catch {
        continue
      }
      for (const path of paths) {
        const rel = relative(repo, path)
        if (rel.startsWith('frontend/src/test/')) continue
        readFileSync(path, 'utf8').split('\n').forEach((text, i) => {
          const code = text.trim()
          if (code.startsWith('//') || code.startsWith('*') || code.startsWith('/*') || code.startsWith('<!--')) return
          if (!HAND_MADE.some((pattern) => pattern.test(text))) return
          if (allowed.some((a) => a.file.test(rel) && a.line.test(text))) return
          offenders.push(`${rel}:${i + 1}: ${code}`)
        })
      }
    }
    expect(offenders).toEqual([])
  })
})
