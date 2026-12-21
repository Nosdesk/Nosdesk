<!--
Shared ticket-list row. Used by every dashboard widget that renders a
list of tickets (Assigned Tickets, Recently Viewed, Unassigned Queue)
so the row anatomy stays identical across them: priority rail on the
left, progress-state icon, ticket ID with optional new-activity dot,
title with inline requester name, avatar, and compact relative time.

Fields are flagged optional for shapes that don't carry them (e.g.
`RecentTicket` doesn't include priority or full requester info). The
row degrades gracefully — missing fields simply aren't rendered.
-->
<script setup lang="ts">
import { personName } from '@nosdesk/core/utils/personName'
import { computed } from 'vue'
import { useFluent } from 'fluent-vue'
import { formatCompactRelativeTime, formatDateTime } from '@nosdesk/core/utils/dateUtils'
import UserAvatar from './UserAvatar.vue'
import TicketStatusIcon from './TicketStatusIcon.vue'
import { useCollabSessionStore } from '@/stores/collabSession'
import { useMyWorkspacesStore } from '@/stores/myWorkspaces'
import { useWorkflowStatesStore } from '@nosdesk/core/stores/workflowStates'
import { useSyncTicketsStore } from '@/sync/stores/tickets'
import { buildCollabDocId } from '@nosdesk/core/utils/collabDocId'
import { TERMINAL_CATEGORIES } from '@nosdesk/core/types/workflow'
import type { UserInfo } from '@nosdesk/core/types/user'

const fluent = useFluent()
const t = (k: string, args?: Record<string, string | number>) => fluent.$t(k, args)

const collab = useCollabSessionStore()
const workspaces = useMyWorkspacesStore()
const workflowStates = useWorkflowStatesStore()
const ticketsStore = useSyncTicketsStore()

/**
 * Hover-prefetch the ticket's collaborative session: opens the
 * websocket and IndexedDB load before the click. The session
 * disconnects on its own after the grace window if the user
 * hovers but doesn't navigate. No-op if the session is already
 * active or warm.
 *
 * Skipped silently when the active workspace UUID isn't resolved
 * yet — pre-warming on an unresolved workspace would either build
 * an invalid docId or guess wrong, neither of which is worth a
 * pointless network handshake before the user has clicked.
 */
function prewarmTicket() {
  const uuid = workspaces.activeWorkspace?.workspace_uuid
  if (!uuid) return
  // Keyed by the ticket's immutable UUID (from the pool) so prewarm
  // warms the same doc the editor opens. Best-effort: skip if the pool
  // doesn't have the row yet.
  const ticketUuid = ticketsStore.byId(props.id).value?.uuid
  if (!ticketUuid) return
  collab.warm(buildCollabDocId(uuid, 'ticket', ticketUuid))
}

const props = defineProps<{
  id: number
  /** The ticket's number, shown as `#N`; omitted while unknown. */
  number?: number
  title: string
  /** Foreign key into the workspace's workflow_states catalogue. The
   *  row resolves the state via the Pinia store and derives the
   *  status icon, label, and "closed" affordances from the category +
   *  name. Optional because lightweight response shapes may omit it;
   *  in that case the row renders without the status icon. */
  workflowStateId?: number
  /** Optional — rows sourced from lightweight responses (e.g. recent
   *  views) may not carry priority. The left rail falls back to
   *  transparent in that case, preserving row anatomy. */
  priority?: string
  /** ISO timestamp rendered as compact relative time on the right. */
  timestamp: string
  /** Optional — lightweight response shapes may omit requester
   *  details. When present, the row surfaces name + avatar. */
  requester?: UserInfo | null
  /** True when the ticket has changed since the user last viewed it.
   *  Bolds the title and shows an accent dot before the ID. */
  newActivity?: boolean
  /** Router destination for the row. */
  to: string
}>()

/** Resolved workflow_state row (or undefined when the id is absent
 *  or the store hasn't loaded yet). All other state-derived values
 *  funnel through this one lookup. */
const workflowState = computed(() =>
  props.workflowStateId != null ? workflowStates.findById(props.workflowStateId) : undefined,
)

const statusCategory = computed(() => workflowState.value?.category)
const statusName = computed(() => workflowState.value?.name ?? '')
const isTerminal = computed(() =>
  statusCategory.value ? TERMINAL_CATEGORIES.has(statusCategory.value) : false,
)

function priorityBarClass(priority?: string): string {
  switch (priority) {
    case 'critical': return 'bg-status-error'
    case 'high': return 'bg-priority-high'
    case 'medium': return 'bg-priority-medium'
    case 'low': return 'bg-priority-low/60'
    default: return 'bg-transparent'
  }
}

const priorityLabel = computed(() =>
  props.priority
    ? `${props.priority.charAt(0).toUpperCase()}${props.priority.slice(1)} priority`
    : '',
)

const ariaLabel = computed(() => {
  const parts = [props.number !== undefined ? `Ticket #${props.number}: ${props.title}` : `Ticket: ${props.title}`]
  if (props.priority) parts.push(`${props.priority} priority`)
  if (statusName.value) parts.push(statusName.value)
  return parts.join(', ')
})
</script>

<template>
  <router-link
    :to="to"
    :aria-label="ariaLabel"
    class="relative group block hover:bg-surface-hover transition-colors"
    @mouseenter="prewarmTicket"
    @focus="prewarmTicket"
  >
    <!-- Priority rail — ambient color at the left edge. Always
         rendered so row anatomy is constant across widgets; when
         priority is unknown the rail is transparent. -->
    <span
      aria-hidden="true"
      class="absolute left-0 top-0 bottom-0 w-[3px]"
      :class="priorityBarClass(priority)"
      :title="priorityLabel || undefined"
    />
    <div class="flex items-center gap-2.5 pl-4 pr-3 h-10 min-w-0">
      <TicketStatusIcon :category="statusCategory" :title="statusName || undefined" class="w-3.5 h-3.5" />

      <span class="flex items-center gap-1.5 flex-shrink-0 font-mono text-2xs text-tertiary tabular-nums">
        <span
          v-if="newActivity"
          class="w-1.5 h-1.5 rounded-full bg-accent flex-shrink-0"
          :title="t('tickets-row-new-activity-tooltip')"
          :aria-label="t('tickets-row-new-activity-aria')"
        />
        <span v-if="number !== undefined">#{{ number }}</span>
      </span>

      <div class="flex-1 min-w-0 flex items-baseline gap-2">
        <h3
          class="text-xs-plus truncate min-w-0 group-hover:text-accent transition-colors"
          :class="[
            newActivity ? 'font-semibold' : 'font-medium',
            isTerminal ? 'text-tertiary' : 'text-primary',
          ]"
        >
          {{ title }}
        </h3>
        <span
          v-if="requester"
          class="text-2xs text-tertiary truncate flex-shrink min-w-0 whitespace-nowrap"
          :title="`From ${personName(requester)}`"
        >
          {{ personName(requester) }}
        </span>
      </div>

      <UserAvatar
        v-if="requester"
        :uuid="requester.uuid"
        :fallbackName="personName(requester)"
        :fallbackAvatar="requester.avatar_thumb"
        size="xxs"
        :showName="false"
        :title="`From ${personName(requester)}`"
      />
      <span
        class="text-2xs text-tertiary tabular-nums flex-shrink-0 min-w-[1.75rem] text-right"
        :title="formatDateTime(timestamp)"
      >
        {{ formatCompactRelativeTime(timestamp) }}
      </span>
    </div>
  </router-link>
</template>
