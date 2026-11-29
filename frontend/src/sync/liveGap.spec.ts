/**
 * The cursor says the pool holds every event up to a point, so only a delta
 * or a snapshot moves it. A live frame after a gap in the stream (the app
 * back from the background, the stream reconnecting) carries the server's
 * "now", past events this pool never received; the next delta must still
 * deliver them. A reconnect catches up by delta, pull to refresh takes the
 * workspace snapshot again, a snapshot that doesn't complete is tried again,
 * and a row fetched for an action is cached for the next launch.
 */
import { ref } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import * as pool from '@nosdesk/core/sync/pool'
import { MODEL_VERSIONS_TAG } from './schemaVersions'

const fake = vi.hoisted(() => {
  const dbs = new Map<string, Map<string, unknown>>()
  const meta = (handle: { name: string }) => {
    let m = dbs.get(handle.name)
    if (!m) dbs.set(handle.name, (m = new Map()))
    return m
  }
  const get = (key: string) => async (h: { name: string }) => meta(h).get(key)
  const set = (key: string) => async (h: { name: string }, v: unknown) => {
    meta(h).set(key, v)
  }
  type Row = { aggregate: string; id: string; schema_version?: number; data?: unknown; owners?: string[] }
  /** The cache as the next hydrate reads it, by `aggregate:id`. */
  const rows = new Map<string, Row>()
  const drop = (keys: Array<[string, string]>) => {
    for (const [a, id] of keys) rows.delete(`${a}:${id}`)
  }
  /** How many of the next cache writes reject (a quota, a closed database). */
  const failing = { puts: 0 }
  return {
    dbs,
    rows,
    failing,
    idb: {
      CACHE_GENERATION: 2,
      open: async (user: string, schema: string, slug: string | null) => ({
        db: { close() {} },
        name: `test:${user}:${schema}:${slug}`,
      }),
      wipe: async (name: string) => {
        dbs.delete(name)
      },
      putModels: async (_h: unknown, put: Row[]) => {
        if (failing.puts > 0) {
          failing.puts--
          throw new Error('cache write rejected')
        }
        for (const r of put) rows.set(`${r.aggregate}:${r.id}`, r)
      },
      loadModels: async () => [...rows.values()],
      deleteModel: async (_h: unknown, aggregate: string, id: string) => drop([[aggregate, id]]),
      deleteModels: async (_h: unknown, keys: Array<[string, string]>) => drop(keys),
      deleteModelsOwnedOnlyBy: async () => {},
      putTransaction: async () => {},
      deleteTransaction: async () => {},
      loadTransactions: async () => [],
      setLastSyncId: set('last_sync_id'),
      getLastSyncId: get('last_sync_id'),
      setLastXid8: set('last_xid8'),
      getLastXid8: get('last_xid8'),
      setSchemaHash: set('schema_hash'),
      getSchemaHash: get('schema_hash'),
      setInstanceId: set('instance_id'),
      getInstanceId: get('instance_id'),
      setWorkspaceEpoch: set('workspace_epoch'),
      getWorkspaceEpoch: get('workspace_epoch'),
      setSubscribedGroups: set('subscribed_groups'),
      getSubscribedGroups: get('subscribed_groups'),
      getGroupWatermarks: get('group_watermarks'),
      setGroupWatermarks: async (h: { name: string }, groups: string[], mark: unknown) => {
        const current = { ...((meta(h).get('group_watermarks') as Record<string, unknown>) ?? {}) }
        for (const g of groups) current[g] = mark
        meta(h).set('group_watermarks', current)
      },
      replaceGroupWatermarks: set('group_watermarks'),
      setModelVersionsTag: set('model_versions_tag'),
      getModelVersionsTag: get('model_versions_tag'),
      setSnapshotMaxAge: set('snapshot_max_age_secs'),
      getSnapshotMaxAge: get('snapshot_max_age_secs'),
    },
  }
})

type Event = {
  xid8: number
  sync_id: number
  aggregate: string
  aggregate_id: string
  op: 'I' | 'U' | 'D'
  event_type: string
  schema_version: number
  data: Record<string, unknown>
  groups: string[]
}

/** The server: every group's rows as they stand now, the feed of committed
 * events, and the horizon ("now") snapshots and deltas end at. */
const server = vi.hoisted(() => ({
  horizon: 10,
  rows: {} as Record<string, Map<number, Record<string, unknown>>>,
  events: [] as Event[],
  requests: [] as string[],
  /** How many of the next deltas, and of the next bootstraps, fail. */
  failDeltas: 0,
  failBootstraps: 0,
  /** How many of the next bootstraps send their rows and stop before `__end__`. */
  cutBootstraps: 0,
  /** When set, the next delta is read at once but answered once it resolves. */
  deltaGate: null as null | Promise<void>,
  /** The REST ticket the lazy fetch reads. */
  rest: new Map<number, Record<string, unknown>>(),
}))

vi.mock('./idb', () => fake.idb)
vi.mock('./queue', () => ({ setIdbHandle: () => {}, flush: async () => {} }))
vi.mock('@/utils/collabLocalCache', () => ({ purgeAllCollabDocs: async () => {} }))
vi.mock('@nosdesk/core/services/session', () => ({ sessionGone: () => false }))
vi.mock('@/services/activeWorkspace', () => ({
  workspaceReady: () => true,
  workspaceReadyRef: ref(true),
}))
vi.mock('@nosdesk/core/services/ticketService', () => ({
  default: {
    getTicketById: async (id: number) => {
      const row = server.rest.get(id)
      if (!row) throw new Error('not found')
      return { ...row }
    },
  },
}))
vi.mock('@/sync/stores/tickets', () => ({ apiTicketToSync: (t: unknown) => t }))
vi.mock('@/services/authFetch', () => ({
  authFetch: vi.fn(async (url: string) => {
    server.requests.push(url)
    const params = new URL(url, 'http://x').searchParams
    const groups = (params.get('groups') ?? '').split(',')
    if (url.startsWith('/sync/bootstrap')) {
      if (server.failBootstraps > 0) {
        server.failBootstraps--
        return new Response(null, { status: 503 })
      }
      const cut = server.cutBootstraps > 0
      if (cut) server.cutBootstraps--
      const end = { last_xid8: server.horizon, last_sync_id: server.horizon * 10 }
      const lines: unknown[] = [
        { __meta__: { server_schema: 'h', ...end, groups_granted: groups } },
        ...groups.flatMap((g) =>
          [...(server.rows[g]?.values() ?? [])].map((r) => ({ __model__: 'ticket', ...r })),
        ),
      ]
      if (!cut) lines.push({ __end__: end })
      return new Response(lines.map((l) => JSON.stringify(l)).join('\n') + '\n')
    }
    if (url.startsWith('/sync/delta')) {
      // Read when the request arrives; answered once the gate opens.
      const from = Number(params.get('from_xid8') ?? 0)
      const failed = server.failDeltas > 0
      if (failed) server.failDeltas--
      const actions = server.events.filter(
        (e) => e.xid8 > from && e.groups.some((g) => groups.includes(g)),
      )
      const horizon = server.horizon
      const gate = server.deltaGate
      server.deltaGate = null
      if (gate) await gate
      if (failed) return new Response(null, { status: 503 })
      return new Response(
        JSON.stringify({
          actions,
          last_xid8: horizon,
          last_sync_id: horizon * 10,
          has_more: false,
        }),
      )
    }
    return new Response(null, { status: 404 })
  }),
}))

const {
  hydrate,
  subscribe,
  pullDelta,
  applySseFrame,
  resumeSync,
  refreshFromServer,
  caughtUp,
  syncLoadState,
  useSyncLoadState,
  retrySyncLoad,
  tearDown,
} = await import('./lifecycle')
const { onSyncActions } = await import('@nosdesk/core/sync/observers')

const WORKSPACE = 'workspace:6'
const DB = 'test:u1:h:acme'
const NOW = new Date('2026-11-28T09:00:00Z').getTime()

const meta = () => fake.dbs.get(DB)!
const bootstraps = () => server.requests.filter((u) => u.startsWith('/sync/bootstrap'))
const deltaCursors = () =>
  server.requests
    .filter((u) => u.startsWith('/sync/delta'))
    .map((u) => Number(new URL(u, 'http://x').searchParams.get('from_xid8') ?? 0))

/** A ticket write committed on the server at the next xid8: the row as it
 * now stands, and its event in the feed. Returns the event as SSE sends it. */
function write(
  id: number,
  fields: Record<string, unknown>,
  op: 'I' | 'U' = 'I',
  group = WORKSPACE,
): Event {
  server.horizon += 1
  const rows = (server.rows[group] ??= new Map())
  const row = { ...(rows.get(id) ?? {}), id, ...fields }
  rows.set(id, row)
  const event: Event = {
    xid8: server.horizon,
    sync_id: server.horizon * 10,
    aggregate: 'ticket',
    aggregate_id: String(id),
    op,
    event_type: op === 'I' ? 'ticket.created' : 'ticket.updated',
    schema_version: 1,
    data: op === 'I' ? row : { id, ...fields },
    groups: [group],
  }
  server.events.push(event)
  return event
}

/** A frame as the SSE bridge hands it on: its events and the server's now. */
function frame(...events: Event[]): void {
  applySseFrame(events as never[], server.horizon, server.horizon * 10)
}

/** Open the workspace on a fresh device: one snapshot, cursor at 10. */
async function launch(): Promise<void> {
  await hydrate('u1', 'h', '', 'acme', '')
  await subscribe(WORKSPACE)
  expect(pool.getLastXid8()).toBe(10)
  expect(caughtUp.value).toBe(true)
}

beforeEach(() => {
  vi.useFakeTimers({
    toFake: ['Date', 'setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'performance'],
  })
  vi.setSystemTime(NOW)
  fake.dbs.clear()
  fake.dbs.set(DB, new Map<string, unknown>([['schema_hash', 'h']]))
  fake.rows.clear()
  fake.failing.puts = 0
  server.horizon = 10
  server.rows = { [WORKSPACE]: new Map([[1, { id: 1, title: 'Ticket 1', status: 'open' }]]) }
  server.events = []
  server.requests = []
  server.failDeltas = 0
  server.failBootstraps = 0
  server.cutBootstraps = 0
  server.deltaGate = null
  server.rest = new Map()
})

afterEach(async () => {
  await tearDown()
  vi.useRealTimers()
})

describe('a live frame after a gap in the stream', () => {
  it("doesn't move the cursor past the tickets created during the gap", async () => {
    await launch()
    // The app was in the background: ticket 253 was created and no frame
    // brought it. Back in the foreground, the stream reconnects and a frame
    // for ticket 254 arrives before the next poll.
    write(253, { title: 'Created in the gap' })
    const live = write(254, { title: 'Created after the reconnect' })
    frame(live)

    expect(pool.has('ticket', 254), 'the frame applies its row').toBe(true)
    expect(pool.getLastXid8(), 'the frame leaves the cursor alone').toBe(10)
    await vi.advanceTimersByTimeAsync(0)
    expect(meta().get('last_xid8'), 'nor is a moved cursor cached').toBe(10)

    await pullDelta()
    expect(deltaCursors().at(-1)).toBe(10)
    expect(pool.has('ticket', 253), 'the gap ticket arrives').toBe(true)
    expect(pool.getLastXid8()).toBe(12)
    expect(meta().get('last_xid8')).toBe(12)
  })

  it('tells observers once about a frame the next delta delivers again', async () => {
    await launch()
    const seen: number[] = []
    const stop = onSyncActions((actions) => seen.push(...actions.map((a) => a.sync_id)))
    write(253, { title: 'Created in the gap' })
    frame(write(254, { title: 'Live' }))
    await pullDelta()
    await pullDelta()
    stop()
    expect(seen).toEqual([120, 110])
  })

  it('a reconnect takes the session off caught up and catches up by delta', async () => {
    await launch()
    write(253, { title: 'Created in the gap' })
    let resumed: Promise<void> | null = null
    let openGate!: () => void
    server.deltaGate = new Promise<void>((resolve) => (openGate = resolve))

    resumed = resumeSync(true)
    expect(caughtUp.value, 'not known to reflect the server').toBe(false)
    // A frame during the catch-up applies but is not trusted.
    frame(write(254, { title: 'Live' }))
    expect(pool.getLastXid8()).toBe(10)

    openGate()
    await resumed
    expect(pool.has('ticket', 253)).toBe(true)
    expect(pool.has('ticket', 254)).toBe(true)
    expect(caughtUp.value).toBe(true)
  })

  it('keeps a frame newer than the delta that was in flight when it landed', async () => {
    await launch()
    write(1, { status: 'pending' }, 'U')
    let openGate!: () => void
    server.deltaGate = new Promise<void>((resolve) => (openGate = resolve))
    // The delta is read at xid8 11; ticket 1 is closed at 12 while it is
    // on its way, and the frame lands first.
    const polling = pullDelta()
    await vi.waitFor(() => expect(deltaCursors()).toHaveLength(1))
    const seen: number[] = []
    const stop = onSyncActions((actions) => seen.push(...actions.map((a) => a.sync_id)))
    frame(write(1, { status: 'closed' }, 'U'))
    openGate()
    await polling

    expect(pool.get('ticket', 1)).toMatchObject({ status: 'closed' })
    expect(pool.getLastXid8()).toBe(11)
    // The next delta brings the close again; observers heard of it already.
    await pullDelta()
    stop()
    expect(pool.get('ticket', 1)).toMatchObject({ status: 'closed' })
    expect(seen).toEqual([120, 110])
  })
})

describe('pull to refresh', () => {
  it('brings back a ticket the cursor is already past', async () => {
    await launch()
    // A pool that lacks ticket 253 though the cursor is past its event (what
    // a frame moving the cursor after a gap used to leave behind).
    server.rows[WORKSPACE].set(253, { id: 253, title: 'Skipped' })
    write(2, { title: 'Ticket 2' })
    await pullDelta()
    expect(pool.has('ticket', 253), 'a delta alone does not bring it').toBe(false)

    write(254, { title: 'While refreshing' })
    await refreshFromServer()
    expect(pool.has('ticket', 253)).toBe(true)
    expect(pool.has('ticket', 254)).toBe(true)
    expect(fake.rows.has('ticket:253')).toBe(true)
    // The cursor held while the snapshot streamed; the delta closing it
    // replayed from 11.
    expect(deltaCursors().at(-1)).toBe(11)
    expect(pool.getLastXid8()).toBe(12)
  })
})

describe('opening a ticket before the launch catch-up got through', () => {
  it("doesn't skip the workspace events of the offline span", async () => {
    // Last session left the workspace cached and watermarked at 10.
    const m = meta()
    m.set('last_xid8', 10)
    m.set('last_sync_id', 100)
    m.set('model_versions_tag', MODEL_VERSIONS_TAG)
    m.set('group_watermarks', { [WORKSPACE]: { xid8: 10, at: NOW - 60_000 } })
    fake.rows.set('ticket:1', {
      aggregate: 'ticket',
      id: '1',
      schema_version: 1,
      data: { id: 1, title: 'Ticket 1' },
      owners: [WORKSPACE],
    })
    // Ticket 253 was created while the app was closed.
    write(253, { title: 'Created while away' })
    server.failDeltas = 1
    await hydrate('u1', 'h', '', 'acme', '')
    await subscribe(WORKSPACE)
    expect(caughtUp.value, 'the catch-up failed').toBe(false)

    server.rows['ticket:9'] = new Map([[9, { id: 9, title: 'Ticket 9' }]])
    write(254, { title: 'Later' })
    await subscribe('ticket:9')
    await pullDelta()

    expect(pool.has('ticket', 253), 'the offline span arrives').toBe(true)
    expect(Math.min(...deltaCursors().slice(1))).toBe(10)
    expect(pool.getLastXid8()).toBe(server.horizon)
  })
})

describe('a snapshot that does not complete', () => {
  it('is taken again by the poll, and the session is not caught up meanwhile', async () => {
    server.cutBootstraps = 1
    await hydrate('u1', 'h', '', 'acme', '')
    await subscribe(WORKSPACE)
    expect(bootstraps()).toHaveLength(1)
    expect(caughtUp.value).toBe(false)

    // The poll's delta doesn't make an unloaded workspace look empty.
    await vi.advanceTimersByTimeAsync(10_000)
    expect(caughtUp.value).toBe(false)
    expect(bootstraps()).toHaveLength(1)

    await vi.advanceTimersByTimeAsync(30_000)
    await vi.waitFor(() => expect(caughtUp.value).toBe(true))
    expect(bootstraps()).toHaveLength(2)
    expect(pool.has('ticket', 1)).toBe(true)
    expect(meta().get('group_watermarks')).toMatchObject({ [WORKSPACE]: { xid8: server.horizon } })
  })

  it('is taken again at once when the stream reconnects', async () => {
    server.failBootstraps = 1
    await hydrate('u1', 'h', '', 'acme', '')
    await subscribe(WORKSPACE)
    expect(pool.has('ticket', 1)).toBe(false)

    await resumeSync(true)
    await vi.waitFor(() => expect(pool.has('ticket', 1)).toBe(true))
    expect(bootstraps()).toHaveLength(2)
  })
})

describe('a ticket fetched for an update the pool had no row for', () => {
  it('is cached, so the next launch has it', async () => {
    await launch()
    // Ticket 300 became visible to this viewer; only its update came live.
    server.rows[WORKSPACE].set(300, { id: 300, title: 'Shown', status: 'open' })
    server.rest.set(300, { id: 300, title: 'Shown', status: 'open' })
    frame(write(300, { status: 'pending' }, 'U'))
    await vi.waitFor(() => expect(fake.rows.has('ticket:300')).toBe(true))
    expect(fake.rows.get('ticket:300')?.owners).toEqual([WORKSPACE])

    await pullDelta()
    await tearDown()
    await hydrate('u1', 'h', '', 'acme', '')
    expect(pool.has('ticket', 300)).toBe(true)
  })
})

describe('a group load state', () => {
  it('reads loading, then ready, and reconnecting across a gap', async () => {
    const live = useSyncLoadState(WORKSPACE)
    expect(live.value).toBe('idle')
    await hydrate('u1', 'h', '', 'acme', '')
    const subscribing = subscribe(WORKSPACE)
    expect(live.value).toBe('loading')
    await subscribing
    expect(live.value).toBe('ready')

    let openGate!: () => void
    server.deltaGate = new Promise<void>((resolve) => (openGate = resolve))
    const resumed = resumeSync(true)
    expect(live.value).toBe('reconnecting')
    openGate()
    await resumed
    expect(live.value).toBe('ready')
  })

  it('reads failed only for a snapshot that did not complete, until a retry loads it', async () => {
    server.failBootstraps = 1
    await hydrate('u1', 'h', '', 'acme', '')
    await subscribe(WORKSPACE)
    expect(syncLoadState(WORKSPACE)).toBe('failed')
    // A delta getting through is not a load of a group never snapshotted.
    await pullDelta()
    expect(syncLoadState(WORKSPACE)).toBe('failed')

    const retrying = retrySyncLoad()
    await vi.waitFor(() => expect(syncLoadState(WORKSPACE)).not.toBe('failed'))
    await retrying
    await vi.waitFor(() => expect(syncLoadState(WORKSPACE)).toBe('ready'))
    expect(pool.has('ticket', 1)).toBe(true)
  })

  it('reads failed, not loading for good, when the snapshot read throws, and the poll takes it again', async () => {
    await hydrate('u1', 'h', '', 'acme', '')
    fake.failing.puts = 1
    await subscribe(WORKSPACE)
    expect(syncLoadState(WORKSPACE)).toBe('failed')

    server.requests = []
    await vi.advanceTimersByTimeAsync(40_000)
    expect(bootstraps().length, 'the poll takes the owed snapshot again').toBeGreaterThan(0)
    await vi.waitFor(() => expect(syncLoadState(WORKSPACE)).toBe('ready'))
    expect(pool.has('ticket', 1)).toBe(true)
  })

  it('stays ready when a refresh of a loaded group fails', async () => {
    await launch()
    server.failBootstraps = 1
    await retrySyncLoad()
    expect(syncLoadState(WORKSPACE)).toBe('ready')
    // Nothing owed: the poll doesn't take it again.
    server.requests = []
    await vi.advanceTimersByTimeAsync(40_000)
    expect(bootstraps()).toEqual([])
  })

  it('reads loading for a warm group until a delta catches its cached rows up', async () => {
    await launch()
    await tearDown()
    server.failDeltas = 1
    await hydrate('u1', 'h', '', 'acme', '')
    expect(pool.has('ticket', 1), 'cached rows paint').toBe(true)
    await subscribe(WORKSPACE)
    expect(syncLoadState(WORKSPACE)).toBe('loading')
    await pullDelta()
    expect(syncLoadState(WORKSPACE)).toBe('ready')
  })
})
