<script setup lang="ts">
/**
 * Shown to the team on a ticket that waits for triage (`isAwaitingTriage`).
 * Assigning it or setting its status takes it out of triage on its own; "Mark
 * as triaged" does so without either. The pool update the write emits
 * removes the banner.
 */
import { computed, ref } from 'vue'
import { updateTicket } from '@nosdesk/core/services/ticketService'
import { isAwaitingTriage } from '@nosdesk/core/sync/views/triage'
import { logger } from '@nosdesk/core/utils/logger'
import Icon from '@/components/common/Icon.vue'
import { useAuthStore } from '@/stores/auth'
import { useSyncTicketsStore } from '@/sync/stores/tickets'
import { useWorkspaceCapabilities } from '@/composables/useWorkspaceCapabilities'

const props = defineProps<{ ticketId: number }>()

const auth = useAuthStore()
const ticket = useSyncTicketsStore().byId(() => props.ticketId)
const { approvalsHeld } = useWorkspaceCapabilities()

const awaiting = computed(
  () =>
    auth.isTechnician &&
    !!ticket.value &&
    isAwaitingTriage(ticket.value, { approvalsHeld: approvalsHeld.value }),
)

const marking = ref(false)
async function markTriaged() {
  if (marking.value) return
  marking.value = true
  try {
    await updateTicket(props.ticketId, { triage_state: 'triaged' })
  } catch (error) {
    logger.error('Failed to mark ticket triaged', { error, ticketId: props.ticketId })
  } finally {
    marking.value = false
  }
}
</script>

<template>
  <div
    v-if="awaiting"
    class="flex items-center gap-3 rounded-lg border border-accent/30 bg-accent-muted px-3 py-2 text-sm"
  >
    <Icon name="inbox" size="sm" class="text-accent-ui flex-shrink-0" />
    <span class="flex-1 text-primary">{{ $t('ticket-triage-banner-text') }}</span>
    <button
      type="button"
      class="px-2 py-1 rounded text-xs border border-default hover:bg-hover disabled:opacity-50"
      :disabled="marking"
      @click="markTriaged"
    >
      {{ $t('ticket-triage-mark-triaged') }}
    </button>
  </div>
</template>
