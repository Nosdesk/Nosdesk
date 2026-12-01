<script setup lang="ts">
/**
 * The picker an editor's `@` and `#` triggers open: people for `@`, tickets
 * from the workspace pool for `#`. The comment composer and the notes editor
 * both mount this one component, so the two search, look and take keys the
 * same way.
 *
 * The editor's mention plugins drive it: pass the exposed `onStateChange`
 * and `onKeyDown` to `createMentionPlugins`. Picking inserts into the
 * editor's own schema, so a ticket becomes the same `ticket_link` node a
 * pasted or dropped ticket does.
 */
import { computed, nextTick, ref, watch } from 'vue';
import type { EditorView } from 'prosemirror-view';
import Spinner from '@/components/common/Spinner.vue';
import UserAvatar from '@/components/UserAvatar.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import {
  closeMention,
  insertMention,
  insertTicketReference,
  type MentionKey,
  type MentionState,
  type MentionUser,
} from '@/plugins/prosemirror-mentions';
import { useUserMentionSearch } from '@/composables/useUserMentionSearch';
import { useTicketReferenceSearch } from '@/composables/useTicketReferenceSearch';
import { useWorkflowStatesStore } from '@nosdesk/core/stores/workflowStates';
import { shareableTicketUrl } from '@/utils/shareUrl';
import { ticketNumber } from '@/utils/ticketNumbers';
import type { SyncTicket } from '@/sync/stores/tickets';

const props = defineProps<{
  /** The editor the picker inserts into; null before it exists. */
  view: () => EditorView | null;
}>();

const dropdownRef = ref<HTMLElement | null>(null);

// One plugin tracks both triggers; `trigger` says which picker is open.
const mentionState = ref<MentionState>({
  active: false,
  trigger: '@',
  query: '',
  from: 0,
  to: 0,
  position: null,
});
const selectedIndex = ref(0);
const pickingTickets = computed(() => mentionState.value.active && mentionState.value.trigger === '#');

// Empty while no `@` picker is open, so an idle editor runs no search.
const userQuery = computed(() =>
  mentionState.value.active && mentionState.value.trigger === '@' ? mentionState.value.query : '',
);
const { users, isLoading: isSearching } = useUserMentionSearch(userQuery, { limit: 8 });
// `#` filters the workspace pool synchronously: only tickets this person
// can already see, nothing to await.
const tickets = useTicketReferenceSearch(() => (pickingTickets.value ? mentionState.value.query : ''));
const workflowStates = useWorkflowStatesStore();

const resultCount = computed(() => (pickingTickets.value ? tickets.value.length : users.value.length));
watch([users, tickets], () => {
  selectedIndex.value = 0;
});

// Fixed positioning so the dropdown stays inside the viewport.
const dropdownStyle = computed<Partial<Record<string, string>>>(() => {
  if (!mentionState.value.active || !mentionState.value.position) {
    return { display: 'none' };
  }

  const { top, left } = mentionState.value.position;
  const dropdownHeight = 280;
  const dropdownWidth = 300;
  const viewportHeight = window.innerHeight;
  const viewportWidth = window.innerWidth;
  const padding = 8;

  const wouldOverflowBottom = top + dropdownHeight + padding > viewportHeight;
  const adjustedLeft = Math.min(left, viewportWidth - dropdownWidth - padding);

  return {
    display: 'block',
    position: 'fixed',
    top: wouldOverflowBottom ? 'auto' : `${top + padding}px`,
    bottom: wouldOverflowBottom ? `${viewportHeight - top + padding}px` : 'auto',
    left: `${Math.max(padding, adjustedLeft)}px`,
  };
});

function onStateChange(state: MentionState) {
  mentionState.value = state;
}

function selectUser(user: MentionUser) {
  const view = props.view();
  if (!view) return;
  insertMention(view, user, view.state.schema.nodes.mention);
}

// The same `ticket_link` node, with the same attributes, that paste and
// drop insert.
function selectTicket(ticket: SyncTicket) {
  const view = props.view();
  if (!view) return;
  insertTicketReference(
    view,
    { id: ticket.id, href: shareableTicketUrl(ticket) },
    view.state.schema.nodes.ticket_link,
  );
}

function selectCurrent(): boolean {
  if (pickingTickets.value) {
    const ticket = tickets.value[selectedIndex.value];
    if (!ticket) return false;
    selectTicket(ticket);
    return true;
  }
  const user = users.value[selectedIndex.value];
  if (!user) return false;
  selectUser(user);
  return true;
}

function scrollToSelected() {
  void nextTick(() => {
    const selected = dropdownRef.value?.querySelector('.selected') as HTMLElement | null;
    selected?.scrollIntoView({ block: 'nearest' });
  });
}

/** A navigation key while a picker is open. True when the picker used it. */
function onKeyDown(key: MentionKey): boolean {
  const view = props.view();
  if (!mentionState.value.active || !view) return false;

  switch (key) {
    case 'ArrowDown':
      selectedIndex.value = Math.max(0, Math.min(selectedIndex.value + 1, resultCount.value - 1));
      scrollToSelected();
      return true;
    case 'ArrowUp':
      selectedIndex.value = Math.max(selectedIndex.value - 1, 0);
      scrollToSelected();
      return true;
    case 'Enter':
    case 'Tab':
      return selectCurrent();
    case 'Escape':
      closeMention(view);
      return true;
  }
  return false;
}

defineExpose({ onStateChange, onKeyDown });
</script>

<template>
  <!-- Teleported to body for positioning. Mousedown is held so a click on a
       row doesn't blur the editor, which would close the picker first. -->
  <Teleport to="body">
    <Transition
      enter-active-class="transition ease-out duration-100"
      enter-from-class="transform opacity-0 scale-95"
      enter-to-class="transform opacity-100 scale-100"
      leave-active-class="transition ease-in duration-75"
      leave-from-class="transform opacity-100 scale-100"
      leave-to-class="transform opacity-0 scale-95"
    >
      <div
        v-if="mentionState.active"
        ref="dropdownRef"
        class="mention-dropdown"
        :style="dropdownStyle"
        @mousedown.prevent
      >
        <div v-if="mentionState.query" class="px-3 py-2 text-xs text-tertiary border-b border-default bg-surface-alt">
          {{ $t('editor-mention-searching', { query: mentionState.query }) }}
        </div>

        <!-- Tickets (`#`): from the workspace pool, so never loading -->
        <template v-if="pickingTickets">
          <div v-if="!mentionState.query" class="px-3 py-4 text-center text-sm text-tertiary">
            {{ $t('editor-ticket-picker-prompt') }}
          </div>
          <div v-else-if="tickets.length > 0" class="max-h-48 overflow-y-auto">
            <button
              v-for="(ticket, index) in tickets"
              :key="ticket.id"
              type="button"
              class="w-full px-3 py-2 flex items-center gap-3 text-left hover:bg-surface-alt transition-colors"
              :class="{ 'bg-surface-alt selected': index === selectedIndex }"
              @click="selectTicket(ticket)"
              @mouseenter="selectedIndex = index"
            >
              <span class="text-xs text-tertiary tabular-nums shrink-0">#{{ ticketNumber(ticket) }}</span>
              <span class="flex-1 min-w-0 text-sm font-medium text-primary truncate">{{ ticket.title }}</span>
              <StatusBadge
                type="status"
                :workflow-state="workflowStates.findById(ticket.workflow_state_id) ?? null"
                custom-classes="text-xs px-1.5 py-0.5 rounded border whitespace-nowrap"
                :compact="true"
              />
            </button>
          </div>
          <div v-else class="px-3 py-4 text-center text-sm text-tertiary">
            {{ $t('editor-ticket-picker-empty') }}
          </div>
        </template>

        <div v-else-if="isSearching" class="px-3 py-4 flex items-center justify-center text-accent">
          <Spinner />
        </div>

        <!-- People (`@`) -->
        <div v-else-if="users.length > 0" class="max-h-48 overflow-y-auto">
          <button
            v-for="(user, index) in users"
            :key="user.uuid"
            type="button"
            class="w-full px-3 py-2 flex items-center gap-3 text-left hover:bg-surface-alt transition-colors"
            :class="{ 'bg-surface-alt selected': index === selectedIndex }"
            @click="selectUser(user)"
            @mouseenter="selectedIndex = index"
          >
            <UserAvatar
              :uuid="user.uuid"
              :fallback-name="user.name"
              :fallback-avatar="user.avatar_thumb || user.avatar_url"
              size="sm"
              :show-name="false"
            />
            <div class="flex-1 min-w-0">
              <p class="text-sm font-medium text-primary truncate">{{ user.name }}</p>
              <p v-if="user.email" class="text-xs text-tertiary truncate">{{ user.email }}</p>
            </div>
          </button>
        </div>

        <div v-else class="px-3 py-4 text-center text-sm text-tertiary">
          {{ $t('editor-mention-no-results') }}
        </div>

        <div class="px-3 py-2 text-xs text-tertiary border-t border-default bg-surface-alt flex items-center gap-4">
          <span><kbd class="px-1 py-0.5 bg-surface rounded text-xs">↑↓</kbd> {{ $t('editor-mention-hint-navigate') }}</span>
          <span><kbd class="px-1 py-0.5 bg-surface rounded text-xs">Enter</kbd> {{ $t('editor-mention-hint-select') }}</span>
          <span><kbd class="px-1 py-0.5 bg-surface rounded text-xs">Esc</kbd> {{ $t('editor-mention-hint-close') }}</span>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style>
/* Global: the dropdown is teleported to body. Print hides it by this class. */
.mention-dropdown {
  z-index: 300; /* z-overlay */
  min-width: 250px;
  max-width: 350px;
  background-color: var(--color-surface);
  border: 1px solid var(--color-default);
  border-radius: 0.5rem;
  box-shadow: 0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -2px rgba(0, 0, 0, 0.05);
  overflow: hidden;
}
</style>
