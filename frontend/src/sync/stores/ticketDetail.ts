/**
 * Ticket detail sync facade.
 *
 * Pool-native view-model for the ticket detail page. Everything the
 * page renders is derived from the sync object pool (fed by the
 * `ticket:<id>` bootstrap + the live sync stream), so the detail view
 * shares one real-time substrate with the list / board views instead
 * of a parallel REST + discrete-SSE encoding.
 *
 * Reads: the ticket row, its comments + attachments, device links
 * (`ticket_asset`), ticket links (`linked_ticket`), and project
 * memberships (`project_ticket`) come straight from the pool;
 * requester / assignee / comment authors resolve through the user
 * roster, and the cycle chip through the lazy `cycle` reference.
 *
 * Writes: scalar ticket fields go through `dispatchOptimistic` (the
 * crash-safe push queue, same path the board uses). Tags / watch and
 * the relation mutations (comment, link, asset, project) keep their
 * dedicated REST endpoints — those emit the `sync_actions` that flow
 * back through the pool — with an optimistic pool mutation for instant
 * feedback and an inverse on failure.
 *
 * Folds what `useTicketData` / `useTicketComments` /
 * `useTicketRelationships` / `useTicketAssets` / `useTicketMutations`
 * used to do, minus the REST-fetch-then-mutate-a-local-ref model.
 */
import { computed, ref, toValue, type MaybeRefOrGetter } from 'vue'
import { useRouter } from 'vue-router'
import { useEntity, useReference, useAggregate } from '@nosdesk/core/sync/composables'
import * as pool from '@nosdesk/core/sync/pool'
import { dispatchOptimistic } from '@/sync/queue'
import { planPatchEffects } from '@nosdesk/core/utils/ticketPlan'
import { useWorkflowStatesStore } from '@nosdesk/core/stores/workflowStates'
import { useRecentTicketsStore } from '@/stores/recentTickets'
import { logger } from '@nosdesk/core/utils/logger'
import { formatDateTime } from '@nosdesk/core/utils/dateUtils'
import ticketService, { getCommentsByTicketId } from '@nosdesk/core/services/ticketService'
import { projectService } from '@nosdesk/core/services/projectService'
import { stashPreview } from '@/services/attachmentPreviewCache'
import { registerOptimisticCreate, clearOptimisticCreate, isEchoSuppressed } from '@/sync/optimisticCreates'
import { replyStarted, replyFinished } from '@/sync/repliesInFlight'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { UPLOAD_TOO_LARGE } from '@nosdesk/core/services/uploadLimits'
import { isCancellation } from '@nosdesk/core/utils/cancellation'
import { resendMark, useTicketDraftsStore } from '@nosdesk/core/stores/ticketDrafts'
import { useTicketUiStore, type StagedAttachment } from '@nosdesk/core/stores/ticketUi'
import { htmlHasText } from '@nosdesk/core/utils/inertHtml'
import { activeWorkspaceSlug } from '@/services/activeWorkspace'
import { translate } from '@/i18n'
import { isNotFoundError } from '@/utils/errors'
import type { TicketPriority } from '@nosdesk/core/constants/ticketOptions'
import type { CardWorkflowState } from '@nosdesk/core/sync/views/types'
import type { Asset } from '@nosdesk/core/types/asset'
import type { Project } from '@nosdesk/core/types/project'
import type { CommentWithAttachments, Attachment } from '@nosdesk/core/types/comment'
import type { PlatformRole } from '@nosdesk/core/types/user'
import type { WorkspaceRole } from '@nosdesk/core/types/workspace'
import type { TicketCategory } from '@nosdesk/core/types/category'
import { DEFAULT_TICKET_VIEW, ticketListLink } from '@/utils/ticketListLink'

/** Ticket row as it lands in the pool for the detail view: the board
 * `SyncTicket` plus the detail-only scalars Stage 1 added to the
 * bootstrap + `ticket.updated` emit. */
interface SyncTicketDetail {
  id: number
  /** Absent only on a server older than ticket numbers. */
  number?: number
  title: string
  workflow_state: CardWorkflowState | null
  workflow_state_id: number
  priority: TicketPriority
  requester_uuid: string | null
  assignee_uuid: string | null
  category_id: number | null
  /** Who the job is for (`ClientRow.id`), staff only. */
  client_id?: number | null
  due_date: string | null
  /** Optional planning start for the gantt. Null means unplanned. */
  start_date?: string | null
  /** The plan: the times on the two dates, the place in the day and the
   *  size in minutes. See `CardData`. */
  due_time?: string | null
  start_time?: string | null
  rank?: string | null
  estimate_minutes?: number | null
  recurrence_rule: string | null
  resolution_notes: string | null
  tag_ids?: number[]
  watcher_uuids?: string[]
  cycle_id?: number | null
  sla?: import('@nosdesk/core/types/sla').SlaPill | null
  /** Per-ticket SLA override: `'auto'` (normal) or `'none'` (SLA removed). */
  sla_override?: 'auto' | 'none'
  /** Untimed: SLA removed, imported, or the ticket predates SLA being turned
   * back on. The ticket offers "turn SLA on". Absent from an older backend. */
  sla_untimed?: boolean
  created_by?: string | null
  closed_by?: string | null
  closed_at?: string | null
  submitted_via?: string | null
  origin_channel_id?: number | null
  merged_into_ticket_id?: number | null
  merged_at?: string | null
  merged_by_user_uuid?: string | null
  spam_suspected?: boolean
  approval_state?: 'pending' | 'approved' | 'declined' | 'skipped' | null
  created_at: string
  updated_at: string
}

interface PoolComment {
  id: number
  ticket_id: number
  user_uuid: string
  content: string
  is_internal: boolean
  content_format?: string
  // Render tier (see CommentRenderKind). Carried through the pool so
  // CommentContent picks inline vs iframe without a REST round-trip;
  // absent on legacy rows, where the renderer falls back to format.
  render_kind?: string | null
  // Backend quote split (email comments): the visible reply and the
  // collapsed prior thread. Absent on UI-authored comments and rows
  // synced before the fields joined the emit/bootstrap payloads —
  // CommentContent then falls back to `content`.
  new_content?: string | null
  quoted_content?: string | null
  created_at: string
}

interface PoolAttachment {
  id: number
  comment_id: number | null
  name: string
  url: string
  mime_type?: string | null
  file_size?: number | null
}

interface TicketAssetRow {
  ticket_id: number
  asset_id: number
}
interface LinkedTicketRow {
  ticket_id: number
  linked_ticket_id: number
}
interface ProjectTicketRow {
  project_id: number
  ticket_id: number
}

interface PoolUser {
  uuid: string
  name: string
  email?: string
  platform_role?: string
  workspace_role?: string | null
  avatar_url?: string | null
  avatar_thumb?: string | null
}

/**
 * Why a reply (or note) wasn't sent, in words for the person who wrote it: a
 * file the server refused (named, and why), attachments too large, no
 * connection, or else just that it failed. Reads the server's code, never its
 * message; the server logs the detail.
 */
function sendFailureMessage(err: unknown, kind: 'reply' | 'note'): string {
  const e = err as {
    code?: unknown
    response?: { status?: unknown; data?: { code?: unknown; file?: unknown } }
  } | null
  const code = e?.response?.data?.code
  const file = e?.response?.data?.file
  const name = typeof file === 'string' && file ? file : null
  const what = kind === 'note' ? 'note' : 'reply'
  if (code === 'FILE_TYPE_NOT_ALLOWED' && name) {
    return translate(
      'ticket-comments-send-failed-file-type',
      { kind, name },
      `Your ${what} wasn't sent: ${name} can't be attached, as files of this type aren't allowed. Remove it and try again.`,
    )
  }
  if (code === 'INVALID_FILENAME' && name) {
    return translate(
      'ticket-comments-send-failed-file-name',
      { kind, name },
      `Your ${what} wasn't sent: ${name} has a name that can't be used. Rename it and try again.`,
    )
  }
  if (e?.code === UPLOAD_TOO_LARGE || e?.response?.status === 413 || code === 'FILE_TOO_LARGE') {
    return translate(
      'ticket-comments-send-failed-too-large',
      { kind },
      `Your ${what} wasn't sent: its attachments are too large. Remove some and try again.`,
    )
  }
  // Only what axios reports as the connection failing: a request that never got
  // an answer, or timed out. Any other error is not the network's.
  const unanswered = e?.code === 'ERR_NETWORK' || e?.code === 'ECONNABORTED' || e?.code === 'ETIMEDOUT'
  if (unanswered && !e?.response && !isCancellation(err)) {
    return translate(
      'ticket-comments-send-failed-offline',
      { kind },
      `Your ${what} wasn't sent: the server couldn't be reached. Check your connection and try again.`,
    )
  }
  return translate('ticket-comments-send-failed', { kind }, `Your ${what} wasn't sent. Try again.`)
}

/**
 * Put a reply that failed to send back in the ticket's composer, which
 * cleared as it went out: its text, files and internal flag together, since
 * restoring only the text would send an internal note again in public. Its
 * files come back uploaded, so sending it again doesn't upload them again. It
 * is marked with the id it went out with, so sending it again unchanged is the
 * same reply (see `resendClientId`). A draft written since goes after it, and
 * then the whole is a new reply that stays internal if either part was.
 */
function restoreUnsentReply(
  ticketId: number,
  reply: { content: string; attachments: StagedAttachment[]; isInternal: boolean; clientId: string },
): void {
  const drafts = useTicketDraftsStore()
  const ui = useTicketUiStore()
  const current = drafts.getDraft(ticketId)
  const stagedSince = ui.getAttachments(ticketId)
  const writtenSince = htmlHasText(current.content) || stagedSince.length > 0
  drafts.setDraft(
    ticketId,
    writtenSince
      ? {
          content: `${reply.content}${current.content}`,
          isInternal: reply.isInternal || current.isInternal,
        }
      : {
          // Exactly as sent: an Internal switched on in the emptied composer
          // belongs to the next reply, not to this one.
          content: reply.content,
          isInternal: reply.isInternal,
          resend: resendMark(
            reply.clientId,
            reply.content,
            reply.attachments.map((a) => a.file),
          ),
        },
  )
  ui.restoreAttachments(ticketId, reply.attachments)
}

/** The failure toast of the last reply on each ticket that wasn't sent, so the
 *  next reply sent from that ticket closes it. Keyed by workspace and ticket
 *  id, since ticket ids repeat across workspaces. */
const failedReplyToasts = new Map<string, string>()

export function useTicketDetail(
  ticketIdRef: MaybeRefOrGetter<number | undefined>,
  /** Workspace ticket categories (reference data loaded by the view),
   * used to resolve the category chip object from `category_id`. */
  categories?: MaybeRefOrGetter<TicketCategory[]>,
) {
  const router = useRouter()
  const workflowStatesStore = useWorkflowStatesStore()
  const recentTicketsStore = useRecentTicketsStore()

  const id = computed<number | null>(() => {
    const v = toValue(ticketIdRef)
    return typeof v === 'number' && Number.isFinite(v) ? v : null
  })

  const row = useEntity<SyncTicketDetail>('ticket', () => id.value)
  const requesterUser = useReference<PoolUser>('user', () => row.value?.requester_uuid ?? null)
  const assigneeUser = useReference<PoolUser>('user', () => row.value?.assignee_uuid ?? null)
  const cycle = useReference<{ id: number; uuid: string; project_id: number; name: string; state: string }>(
    'cycle',
    () => row.value?.cycle_id ?? null,
  )

  const commentAgg = useAggregate<PoolComment>('comment')
  const attachmentAgg = useAggregate<PoolAttachment>('attachment')
  const ticketAssetAgg = useAggregate<TicketAssetRow>('ticket_asset')
  const linkedAgg = useAggregate<LinkedTicketRow>('linked_ticket')
  const projectTicketAgg = useAggregate<ProjectTicketRow>('project_ticket')

  // -------------------- reads --------------------

  const linkedTickets = computed<number[]>(() =>
    id.value == null
      ? []
      : linkedAgg.value.filter((l) => l.ticket_id === id.value).map((l) => l.linked_ticket_id),
  )

  const projects = computed<string[]>(() =>
    id.value == null
      ? []
      : projectTicketAgg.value.filter((p) => p.ticket_id === id.value).map((p) => String(p.project_id)),
  )

  const devices = computed<Asset[]>(() => {
    if (id.value == null) return []
    return ticketAssetAgg.value
      .filter((ta) => ta.ticket_id === id.value)
      .map((ta) => pool.get<Asset>('asset', ta.asset_id))
      .filter((a): a is Asset => a != null)
  })

  const categoryObject = computed<TicketCategory | null>(() => {
    const cid = row.value?.category_id
    if (cid == null) return null
    const list = toValue(categories) ?? []
    return list.find((c) => c.id === cid) ?? null
  })

  /** Assembled object matching the shape `TicketDetails.vue`,
   * `CommentsAndAttachments.vue`, and the modals already consume, so
   * the child contracts don't change — only the data source. */
  const ticket = computed(() => {
    const r = row.value
    if (!r) return null
    return {
      id: r.id,
      number: r.number ?? r.id,
      title: r.title,
      priority: r.priority,
      created: r.created_at,
      modified: r.updated_at,
      requester: r.requester_uuid ?? '',
      assignee: r.assignee_uuid ?? '',
      requester_user: requesterUser.value,
      assignee_user: assigneeUser.value,
      category_id: r.category_id,
      category: categoryObject.value,
      client_id: r.client_id ?? null,
      origin_channel_id: r.origin_channel_id ?? null,
      submitted_via: r.submitted_via ?? null,
      due_date: r.due_date,
      start_date: r.start_date ?? null,
      due_time: r.due_time ?? null,
      start_time: r.start_time ?? null,
      estimate_minutes: r.estimate_minutes ?? null,
      recurrence_rule: r.recurrence_rule,
      created_by: r.created_by ?? null,
      closed_by: r.closed_by ?? null,
      closed_at: r.closed_at ?? null,
      sla: r.sla ?? null,
      sla_override: r.sla_override ?? 'auto',
      sla_untimed: r.sla_untimed ?? r.sla_override === 'none',
      cycle: cycle.value,
      resolution_notes: r.resolution_notes,
      tag_ids: r.tag_ids ?? [],
      watcher_uuids: r.watcher_uuids ?? [],
      workflow_state: r.workflow_state,
      workflow_state_id: r.workflow_state_id,
      projects: projects.value,
      linkedTickets: linkedTickets.value,
      merged_into_ticket_id: r.merged_into_ticket_id ?? null,
      merged_at: r.merged_at ?? null,
      spam_suspected: r.spam_suspected ?? false,
      approval_state: r.approval_state ?? null,
      merged_by_user_uuid: r.merged_by_user_uuid ?? null,
    }
  })

  const comments = computed<CommentWithAttachments[]>(() => {
    if (id.value == null) return []
    // A server echo of a still-pending optimistic create is suppressed (it
    // arrives without its attachments); the temp keeps rendering until the REST
    // reply swaps it for the complete row. Structural, by id (see
    // sync/optimisticCreates + lifecycle.applyActions). No dedup heuristic.
    return commentAgg.value
      .filter((c) => c.ticket_id === id.value)
      .filter((c) => !isEchoSuppressed(c.id))
      .map((c) => {
        const author = pool.get<PoolUser>('user', c.user_uuid)
        const attachments = attachmentAgg.value
          .filter((a) => a.comment_id === c.id)
          .map(
            (a): Attachment => ({
              id: a.id,
              url: a.url,
              name: a.name,
              comment_id: a.comment_id ?? c.id,
              mime_type: a.mime_type ?? undefined,
              file_size: a.file_size ?? undefined,
            }),
          )
        return {
          id: c.id,
          content: c.content,
          content_format: c.content_format as CommentWithAttachments['content_format'],
          render_kind: c.render_kind as CommentWithAttachments['render_kind'],
          new_content: c.new_content ?? null,
          quoted_content: c.quoted_content ?? null,
          user_uuid: c.user_uuid,
          created_at: c.created_at,
          createdAt: c.created_at,
          ticket_id: c.ticket_id,
          is_internal: c.is_internal,
          attachments,
          user: author
            ? {
                uuid: author.uuid,
                name: author.name,
                email: author.email ?? '',
                platform_role: (author.platform_role ?? 'user') as PlatformRole,
                workspace_role: (author.workspace_role ?? null) as WorkspaceRole | null,
                avatar_url: author.avatar_url ?? null,
                avatar_thumb: author.avatar_thumb ?? null,
              }
            : undefined,
        } as CommentWithAttachments
      })
      .sort((a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime())
  })

  const selectedPriority = computed<TicketPriority>(() => row.value?.priority ?? 'low')
  const selectedCategory = computed<number | null>(() => row.value?.category_id ?? null)
  const selectedWorkflowStateId = computed<number | null>(() => row.value?.workflow_state_id ?? null)
  const formattedCreatedDate = computed(() => formatDateTime(row.value?.created_at))
  const formattedModifiedDate = computed(() => formatDateTime(row.value?.updated_at))

  // -------------------- scalar field writes (push queue) --------------------

  /** Optimistic patch of scalar ticket fields via the crash-safe push
   * queue. `forward` lands in the pool immediately; `inverse` restores
   * it if the server rejects. No-op when the row isn't loaded. */
  async function patchTicket(
    forward: Partial<SyncTicketDetail>,
    inverse: Partial<SyncTicketDetail>,
  ): Promise<void> {
    if (id.value == null) return
    await dispatchOptimistic<SyncTicketDetail>('ticket', id.value, { forward, inverse })
  }

  async function updateWorkflowState(newId: number): Promise<void> {
    const r = row.value
    if (!r || r.workflow_state_id === newId) return
    const target = workflowStatesStore.findById(newId)
    await patchTicket(
      {
        workflow_state_id: newId,
        workflow_state: (target as CardWorkflowState | undefined) ?? r.workflow_state,
      },
      { workflow_state_id: r.workflow_state_id, workflow_state: r.workflow_state },
    )
    if (id.value != null) {
      recentTicketsStore.updateTicketData(id.value, { workflow_state_id: newId })
    }
  }

  async function updatePriority(priority: TicketPriority): Promise<void> {
    const r = row.value
    if (!r || r.priority === priority) return
    await patchTicket({ priority }, { priority: r.priority })
  }

  async function updateSlaOverride(value: 'auto' | 'none'): Promise<void> {
    const r = row.value
    const current = r?.sla_override ?? 'auto'
    if (!r) return
    // Turning SLA on for an untimed ticket writes `auto` even when it is
    // already `auto` (it predates SLA being turned back on): the server
    // times it from now, and its event clears `sla_untimed`. The push takes
    // only the ticket's writable fields, so the flag isn't sent.
    const turningOn = value === 'auto' && r.sla_untimed === true
    if (current === value && !turningOn) return
    await patchTicket({ sla_override: value }, { sla_override: current })
  }

  async function updateCategory(categoryStr: string): Promise<void> {
    const r = row.value
    if (!r) return
    const categoryId = categoryStr ? parseInt(categoryStr, 10) : null
    if (r.category_id === categoryId) return
    await patchTicket({ category_id: categoryId }, { category_id: r.category_id })
  }

  /** Who the job is for: a live client, or none. */
  async function updateClient(clientId: number | null): Promise<void> {
    const r = row.value
    if (!r) return
    const before = r.client_id ?? null
    if (before === clientId) return
    await patchTicket({ client_id: clientId }, { client_id: before })
  }

  async function updateRequester(uuid: string): Promise<void> {
    const r = row.value
    if (!r) return
    const next = uuid || null
    if (r.requester_uuid === next) return
    await patchTicket({ requester_uuid: next }, { requester_uuid: r.requester_uuid })
  }

  async function updateAssignee(uuid: string): Promise<void> {
    const r = row.value
    if (!r) return
    const next = uuid || null
    if (r.assignee_uuid === next) return
    await patchTicket({ assignee_uuid: next }, { assignee_uuid: r.assignee_uuid })
    if (id.value != null) recentTicketsStore.updateTicketData(id.value, { assignee: next ?? '' })
  }

  async function updateTitle(title: string): Promise<void> {
    const r = row.value
    if (!r || r.title === title) return
    await patchTicket({ title }, { title: r.title })
    if (id.value != null) recentTicketsStore.updateTicketData(id.value, { title })
  }

  /** A plan write, carrying what the server does with it (a cleared date
   *  clears its time, a move to another day clears the rank) so the row
   *  reads the stored result at once. */
  type PlanField = 'due_date' | 'start_date' | 'due_time' | 'start_time' | 'estimate_minutes'
  async function patchPlan(patch: Partial<Pick<SyncTicketDetail, PlanField>>): Promise<void> {
    const r = row.value
    if (!r) return
    const keys = Object.keys(patch) as PlanField[]
    if (keys.every((k) => (r[k] ?? null) === (patch[k] ?? null))) return
    const forward: Partial<SyncTicketDetail> = { ...patch, ...planPatchEffects(r, patch) }
    const inverse: Partial<SyncTicketDetail> = {}
    for (const k of Object.keys(forward) as (keyof SyncTicketDetail)[]) {
      ;(inverse as Record<string, unknown>)[k] = r[k] ?? null
    }
    await patchTicket(forward, inverse)
  }

  async function updateDueDate(due: string | null): Promise<void> {
    await patchPlan({ due_date: due })
  }

  async function updateStartDate(start: string | null): Promise<void> {
    await patchPlan({ start_date: start })
  }

  async function updateDueTime(time: string | null): Promise<void> {
    await patchPlan({ due_time: time })
  }

  async function updateStartTime(time: string | null): Promise<void> {
    await patchPlan({ start_time: time })
  }

  async function updateEstimate(minutes: number | null): Promise<void> {
    await patchPlan({ estimate_minutes: minutes })
  }

  async function updateRecurrenceRule(rule: string | null): Promise<void> {
    const r = row.value
    if (!r || r.recurrence_rule === rule) return
    await patchTicket({ recurrence_rule: rule }, { recurrence_rule: r.recurrence_rule })
  }

  async function updateResolutionNotes(value: string | null): Promise<void> {
    const r = row.value
    if (!r) return
    const normalised = value && value.trim().length > 0 ? value : null
    if (r.resolution_notes === normalised) return
    await patchTicket({ resolution_notes: normalised }, { resolution_notes: r.resolution_notes })
  }

  // -------------------- tags / watch (dedicated endpoints) --------------------

  async function updateTags(tagIds: number[]): Promise<void> {
    const r = row.value
    if (!r) return
    const previous = r.tag_ids ?? []
    // Route through the crash-safe optimistic queue like the scalar field
    // edits, so an in-flight tag change survives a refresh instead of being a
    // fire-and-forget request that a reload cancels. The server applies
    // `tag_ids` on the ticket sync-push path (set_tags_for_ticket), which emits
    // `ticket.tags_changed`; the SSE echo reconciles the authoritative set.
    await patchTicket({ tag_ids: tagIds }, { tag_ids: previous })
  }

  async function toggleWatch(currentUserUuid: string): Promise<void> {
    if (id.value == null) return
    const r = row.value
    const current = r?.watcher_uuids ?? []
    const isWatching = current.includes(currentUserUuid)
    const optimistic = isWatching
      ? current.filter((u) => u !== currentUserUuid)
      : [...current, currentUserUuid]
    pool.patch<SyncTicketDetail>('ticket', id.value, { watcher_uuids: optimistic })
    try {
      const { watcherService } = await import('@nosdesk/core/services/watcherService')
      if (isWatching) await watcherService.unwatch(id.value)
      else await watcherService.watch(id.value)
    } catch (err) {
      logger.error('Failed to toggle watch', { error: err })
      pool.patch<SyncTicketDetail>('ticket', id.value, { watcher_uuids: current })
    }
  }

  /** Add or remove someone else as a watcher. The server answers with the
   *  new set; the sync echo of `ticket.watcher_added` / `_removed` agrees. */
  async function setWatcher(userUuid: string, watching: boolean): Promise<void> {
    if (id.value == null) return
    const ticketId = id.value
    try {
      const { watcherService } = await import('@nosdesk/core/services/watcherService')
      const uuids = watching
        ? await watcherService.add(ticketId, userUuid)
        : await watcherService.remove(ticketId, userUuid)
      pool.patch<SyncTicketDetail>('ticket', ticketId, { watcher_uuids: uuids })
    } catch (err) {
      logger.error('Failed to change watchers', { error: err })
      useToastStore().error(
        watching
          ? translate('ticket-field-watchers-add-failed', undefined, "The watcher wasn't added.")
          : translate('ticket-field-watchers-remove-failed', undefined, "The watcher wasn't removed."),
      )
    }
  }

  async function deleteTicket(): Promise<void> {
    if (id.value == null) return
    try {
      await ticketService.deleteTicket(id.value)
    } catch (err) {
      // Only admins may delete (the server refuses anyone else with 403);
      // say so rather than leaving the confirm click with no answer.
      logger.error('Error deleting ticket', { ticketId: id.value, error: err })
      useToastStore().error(
        translate('ticket-delete-failed', undefined, "The ticket wasn't deleted. Only admins can delete tickets."),
      )
      return
    }
    router.push(ticketListLink({ view: DEFAULT_TICKET_VIEW }))
  }

  // -------------------- comments --------------------

  const recentlyAddedCommentIds = ref<Set<number>>(new Set())
  function highlightComment(commentId: number): void {
    recentlyAddedCommentIds.value.add(commentId)
    setTimeout(() => recentlyAddedCommentIds.value.delete(commentId), 3000)
  }

  async function addComment(data: {
    content: string
    user_uuid: string
    /** The reply's files, uploaded when they were staged (see useTicketUiStore). */
    attachments: StagedAttachment[]
    is_internal?: boolean
    /** The id a failed send went out with, when this is that reply again. */
    client_id?: string
  }): Promise<void> {
    if (id.value == null) return
    const staged = data.attachments ?? []
    if (!data.content.trim() && staged.length === 0) return

    const ticketId = id.value
    // Ticket ids repeat across workspaces, so a failed reply only goes back
    // to the composer in the workspace it was written in. A switch parks the
    // drafts before it clears the slug, so both are checked.
    const workspace = activeWorkspaceSlug()
    const draftScope = useTicketDraftsStore().getScope()
    const tempId = -Date.now()
    // Client-minted id sent on the create + echoed back as the comment.created
    // sync action's correlation_id, so the optimistic row reconciles
    // structurally (no temp-id swap heuristic). See sync/optimisticCreates.
    // A reply sent again after a failure keeps the id it first went out with.
    const clientId = data.client_id ?? crypto.randomUUID()
    const nowIso = new Date().toISOString()
    // Optimistic comment row in the pool. The real `comment.created`
    // sync action reconciles it (or the REST response below does, if
    // sync is slow).
    pool.upsert<PoolComment>('comment', tempId, {
      id: tempId,
      ticket_id: ticketId,
      user_uuid: data.user_uuid,
      content: data.content,
      is_internal: data.is_internal === true,
      // Match the tier the backend stamps on UI-authored comments so the
      // optimistic bubble renders inline, identical to the reconciled row.
      content_format: 'html',
      render_kind: 'simple',
      created_at: nowIso,
    })

    // Optimistic attachment rows carrying the composer's local blob previews
    // so any type renders instantly (negative id = pending). Once the reply is
    // created each blob is handed to its reconciled server URL via the preview
    // cache; the renderer takes it via useAttachmentSource (localBlob ?? server
    // URL). A reply that fails takes its previews back to the composer.
    const previews = staged.map((a) => a.previewUrl)
    staged.forEach(({ file }, i) => {
      pool.upsert<PoolAttachment>('attachment', tempId - i - 1, {
        id: tempId - i - 1,
        comment_id: tempId,
        name: file.name,
        url: previews[i],
        mime_type: file.type || null,
        file_size: file.size ?? null,
      })
    })

    // Track this pending create so the server's echo (delivered without its
    // attachments) is suppressed from the view until the REST reply below swaps
    // the temp for the complete row. See sync/optimisticCreates.
    registerOptimisticCreate(clientId)
    // Until the reply is created, leaving the page asks first (see repliesInFlight).
    replyStarted()
    // A reply that failed here before goes back to the composer, so whatever
    // goes out next carries it: its failure toast (errors stay until closed)
    // has done its job.
    const replyKey = `${workspace ?? ''}/${ticketId}`
    const failedToast = failedReplyToasts.get(replyKey)
    if (failedToast) {
      failedReplyToasts.delete(replyKey)
      useToastStore().removeToast(failedToast)
    }
    const kind = data.is_internal === true ? 'note' : 'reply'

    let newComment: Awaited<ReturnType<typeof ticketService.addCommentToTicket>> | undefined
    // The request succeeded, whatever its body held.
    let sent = false
    try {
      // The server claims each upload by its id.
      const attachments = staged.flatMap(({ uploaded }) =>
        uploaded ? [{ id: uploaded.id, url: uploaded.url, name: uploaded.name }] : [],
      )
      newComment = await ticketService.addCommentToTicket(
        ticketId,
        data.content,
        attachments,
        data.is_internal === true,
        clientId,
      )
      sent = true
    } catch (err) {
      logger.error('Error adding comment', { ticketId, error: err })
      // The server's echo arrived, so the reply was created and its row now
      // shows: it wasn't lost, and sending it again would post it twice.
      const created = clearOptimisticCreate(clientId) != null
      const restore =
        !created &&
        activeWorkspaceSlug() === workspace &&
        useTicketDraftsStore().getScope() === draftScope
      // The previews go back to the composer with the reply, or go.
      if (!restore) previews.forEach((url) => URL.revokeObjectURL(url))
      if (!created) {
        const toast = useToastStore()
        // The bubble goes, so say why rather than letting the reply vanish.
        if (restore) {
          restoreUnsentReply(ticketId, {
            content: data.content,
            attachments: staged,
            isInternal: data.is_internal === true,
            clientId,
          })
          failedReplyToasts.set(
            replyKey,
            toast.error(sendFailureMessage(err, kind)),
          )
        } else {
          toast.error(
            translate(
              'ticket-comments-send-failed-not-kept',
              { kind },
              kind === 'note'
                ? "Your note wasn't sent. It couldn't be kept because you switched workspace."
                : "Your reply wasn't sent. It couldn't be kept because you switched workspace.",
            ),
          )
        }
      }
    } finally {
      // Sent or not, the reply is no longer sending: its temp rows go here,
      // so nothing after the request can leave a Sending bubble behind.
      pool.remove('comment', tempId)
      previews.forEach((_, i) => pool.remove('attachment', tempId - i - 1))
      replyFinished()
    }
    if (!sent) return
    if (!newComment) {
      // Saved, but the response carried no row to show. Release the server's
      // echo so the sync stream shows the reply instead.
      previews.forEach((url) => URL.revokeObjectURL(url))
      clearOptimisticCreate(clientId)
      return
    }

    // The reply is created. Upsert the authoritative comment (idempotent with
    // the incoming sync action) and its attachments, in the same tick the temp
    // rows went. Hand each image's local blob to its reconciled row (keyed by
    // server URL) so it shows with no reload flash; revoke the rest.
    try {
      pool.upsert<PoolComment>('comment', newComment.id, {
        id: newComment.id,
        ticket_id: newComment.ticket_id,
        user_uuid: newComment.user_uuid,
        content: newComment.content,
        // The saved flag: a resend may be answered with the reply as it was
        // first sent, whatever the toggle says now.
        is_internal: newComment.is_internal ?? data.is_internal === true,
        content_format: newComment.content_format,
        render_kind: newComment.render_kind,
        created_at: newComment.created_at,
      })
      const finals = newComment.attachments ?? []
      finals.forEach((a, i) => {
        const blob = previews[i]
        // Bridge every type's blob across the reconcile; the renderer takes it
        // via useAttachmentSource (localBlob ?? server URL) and revokes on
        // unmount.
        if (blob) stashPreview(a.url, blob)
        pool.upsert<PoolAttachment>('attachment', a.id, {
          id: a.id,
          comment_id: newComment.id,
          name: a.name,
          url: a.url,
          mime_type: a.mime_type ?? null,
          file_size: a.file_size ?? null,
        })
      })
      // Revoke any previews without a reconciled row (count mismatch).
      for (let i = finals.length; i < previews.length; i++) URL.revokeObjectURL(previews[i])
      if (finals.length < staged.length) {
        useToastStore().warning(
          translate(
            'ticket-comments-attachments-missing',
            { kind },
            kind === 'note'
              ? "Your note was sent, but some of its files weren't attached."
              : "Your reply was sent, but some of its files weren't attached.",
          ),
        )
      }
      highlightComment(newComment.id)
    } catch (err) {
      // The reply is saved; only showing it here went wrong. The sync stream
      // brings the row, so it isn't treated as unsent.
      logger.error('Error showing a sent comment', { ticketId, error: err })
    } finally {
      // Un-suppress the server's echo: with the row upserted above, or if that
      // failed, so the echo stands in for it.
      clearOptimisticCreate(clientId)
    }
  }

  async function deleteComment(commentId: number): Promise<void> {
    const snapshot = pool.get<PoolComment>('comment', commentId)
    pool.remove('comment', commentId)
    try {
      await ticketService.deleteComment(commentId)
    } catch (err) {
      // 404 = already gone server-side (a stale local copy); keep it removed
      // rather than resurrecting a phantom the user can never delete.
      if (isNotFoundError(err)) return
      logger.error('Error deleting comment', { commentId, error: err })
      if (snapshot) pool.upsert<PoolComment>('comment', commentId, { ...snapshot })
    }
  }

  async function deleteAttachment(data: {
    commentId: number
    attachmentIndex: number
  }): Promise<void> {
    const att = attachmentAgg.value
      .filter((a) => a.comment_id === data.commentId)
      .sort((a, b) => a.id - b.id)[data.attachmentIndex]
    if (!att) return
    const comment = pool.get<PoolComment>('comment', data.commentId)
    const siblings = attachmentAgg.value.filter((a) => a.comment_id === data.commentId)
    const hasNoRealContent =
      !comment?.content ||
      comment.content.trim() === '' ||
      comment.content.trim().toLowerCase() === 'attachment added'
    if (siblings.length === 1 && hasNoRealContent) {
      await deleteComment(data.commentId)
      return
    }
    const snapshot = pool.get<PoolAttachment>('attachment', att.id)
    pool.remove('attachment', att.id)
    try {
      await ticketService.deleteAttachment(att.id)
    } catch (err) {
      if (isNotFoundError(err)) return
      logger.error('Error deleting attachment', { error: err })
      if (snapshot) pool.upsert<PoolAttachment>('attachment', att.id, { ...snapshot })
    }
  }

  /** Refresh comments from REST into the pool. Used as a fallback by
   * the merge-marker path (the destination's marker comment arrives as
   * a pool row, but a belt-and-braces refetch covers a slow stream). */
  async function refreshComments(): Promise<void> {
    if (id.value == null) return
    try {
      const fresh = await getCommentsByTicketId(id.value)
      for (const c of fresh) {
        pool.upsert<PoolComment>('comment', c.id, {
          id: c.id,
          ticket_id: c.ticket_id,
          user_uuid: c.user_uuid,
          content: c.content,
          is_internal: c.is_internal === true,
          content_format: c.content_format,
          render_kind: c.render_kind,
          created_at: c.created_at,
        })
        for (const a of c.attachments ?? []) {
          pool.upsert<PoolAttachment>('attachment', a.id, {
            id: a.id,
            comment_id: c.id,
            name: a.name,
            url: a.url,
            mime_type: a.mime_type ?? null,
            file_size: a.file_size ?? null,
          })
        }
      }
    } catch {
      // Best-effort; the next delta picks it up.
    }
  }

  // -------------------- relationships (links / projects) --------------------

  const showLinkedTicketModal = ref(false)
  const showProjectModal = ref(false)

  function linkedKey(a: number, b: number): string {
    return `${a}:${b}`
  }

  async function linkTicket(linkedTicketId: number): Promise<void> {
    if (id.value == null || linkedTickets.value.includes(linkedTicketId)) return
    const ticketId = id.value
    pool.upsert<LinkedTicketRow>('linked_ticket', linkedKey(ticketId, linkedTicketId), {
      ticket_id: ticketId,
      linked_ticket_id: linkedTicketId,
    })
    try {
      await ticketService.linkTicket(ticketId, linkedTicketId)
    } catch (err) {
      logger.error('Error linking ticket', { error: err })
      pool.remove('linked_ticket', linkedKey(ticketId, linkedTicketId))
    }
  }

  async function unlinkTicket(linkedTicketId: number): Promise<void> {
    if (id.value == null) return
    const ticketId = id.value
    pool.remove('linked_ticket', linkedKey(ticketId, linkedTicketId))
    try {
      await ticketService.unlinkTicket(ticketId, linkedTicketId)
    } catch (err) {
      logger.error('Error unlinking ticket', { error: err })
      pool.upsert<LinkedTicketRow>('linked_ticket', linkedKey(ticketId, linkedTicketId), {
        ticket_id: ticketId,
        linked_ticket_id: linkedTicketId,
      })
    }
  }

  async function addToProject(project: Project): Promise<void> {
    showProjectModal.value = false
    if (id.value == null || projects.value.includes(String(project.id))) return
    const ticketId = id.value
    const projectId = Number(project.id)
    pool.upsert<ProjectTicketRow>('project_ticket', linkedKey(projectId, ticketId), {
      project_id: projectId,
      ticket_id: ticketId,
    })
    try {
      await projectService.addTicketToProject(project.id, ticketId)
    } catch (err) {
      logger.error('Error adding ticket to project', { error: err })
      pool.remove('project_ticket', linkedKey(projectId, ticketId))
    }
  }

  async function removeFromProject(projectId: string): Promise<void> {
    if (id.value == null) return
    const ticketId = id.value
    const pid = Number(projectId)
    pool.remove('project_ticket', linkedKey(pid, ticketId))
    try {
      await projectService.removeTicketFromProject(pid, ticketId)
    } catch (err) {
      logger.error('Error removing ticket from project', { error: err })
      pool.upsert<ProjectTicketRow>('project_ticket', linkedKey(pid, ticketId), {
        project_id: pid,
        ticket_id: ticketId,
      })
    }
  }

  // -------------------- devices (assets) --------------------

  const showDeviceModal = ref(false)

  async function addDevice(device: Asset): Promise<void> {
    showDeviceModal.value = false
    if (id.value == null || devices.value.some((d) => d.id === device.id)) return
    const ticketId = id.value
    // Ensure the asset row is in the pool so the chip resolves before
    // the bootstrap roster catches a brand-new asset.
    pool.upsert<Asset>('asset', device.id, device)
    pool.upsert<TicketAssetRow>('ticket_asset', linkedKey(ticketId, device.id), {
      ticket_id: ticketId,
      asset_id: device.id,
    })
    try {
      await ticketService.addDeviceToTicket(ticketId, device.id)
    } catch (err) {
      logger.error('Error adding device to ticket', { error: err })
      pool.remove('ticket_asset', linkedKey(ticketId, device.id))
    }
  }

  async function removeDevice(deviceId: number): Promise<void> {
    if (id.value == null) return
    const ticketId = id.value
    pool.remove('ticket_asset', linkedKey(ticketId, deviceId))
    try {
      await ticketService.removeDeviceFromTicket(ticketId, deviceId)
    } catch (err) {
      logger.error('Error removing device from ticket', { error: err })
      pool.upsert<TicketAssetRow>('ticket_asset', linkedKey(ticketId, deviceId), {
        ticket_id: ticketId,
        asset_id: deviceId,
      })
    }
  }

  /** Record a recents entry for this ticket (sidebar "recently viewed"). */
  function recordView(): void {
    if (id.value != null) void recentTicketsStore.recordTicketView(id.value)
  }

  return {
    // reads
    ticket,
    comments,
    devices,
    selectedPriority,
    selectedCategory,
    selectedWorkflowStateId,
    formattedCreatedDate,
    formattedModifiedDate,
    recentlyAddedCommentIds,
    // scalar writes
    updateWorkflowState,
    updatePriority,
    updateSlaOverride,
    updateCategory,
    updateClient,
    updateRequester,
    updateAssignee,
    updateTitle,
    updateDueDate,
    updateStartDate,
    updateDueTime,
    updateStartTime,
    updateEstimate,
    updateRecurrenceRule,
    updateResolutionNotes,
    updateTags,
    toggleWatch,
    setWatcher,
    deleteTicket,
    // comments
    addComment,
    deleteComment,
    deleteAttachment,
    refreshComments,
    // relationships
    showLinkedTicketModal,
    showProjectModal,
    linkTicket,
    unlinkTicket,
    addToProject,
    removeFromProject,
    // devices
    showDeviceModal,
    addDevice,
    removeDevice,
    // misc
    recordView,
  } as const
}

export type UseTicketDetail = ReturnType<typeof useTicketDetail>
