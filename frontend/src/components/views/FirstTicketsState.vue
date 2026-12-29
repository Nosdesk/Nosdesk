<script setup lang="ts">
// The queue before the first ticket ever. One heading, the three ways a
// ticket arrives as links into Setup's sections, and "invite your team". It
// never shows again once the pool holds a ticket (docs/plans/first-run.md
// slice 3). Agents cannot connect a mailbox or share the form, so they
// see the heading and "Create one". The form link is copied only while the
// form is on; while it is off, the link goes to Setup's Request form row.
import { computed } from 'vue'
import { useFluent } from 'fluent-vue'
import { useClipboard } from '@/composables/useClipboard'
import { useToastStore } from '@nosdesk/core/stores/toast'
import { useWorkspacePortal } from '@/composables/useWorkspacePortal'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { setupService } from '@nosdesk/core/services/setupService'
import { SETUP_KEY } from '@/components/admin/setup/setupQuery'

const props = defineProps<{
  /** Workspace admin: shows the mailbox, request form and invite links. */
  isAdmin: boolean
  /** A create is running: the button takes no more presses. */
  creating?: boolean
}>()
const emit = defineEmits<{ (e: 'create'): void }>()

const fluent = useFluent()
const t = (k: string, args?: Record<string, string | number>) => fluent.$t(k, args)
const toast = useToastStore()
const { copy } = useClipboard()

// The public request form lives on the workspace's portal, which on hosted is
// not the origin this page is served from.
const { portalUrl } = useWorkspacePortal()
const requestFormUrl = computed(() => portalUrl('/submit-ticket'))

// The form's real switch, from the Setup read (admins only).
const setupQuery = useWorkspaceQuery({
  key: SETUP_KEY,
  query: () => setupService.get(),
  enabled: () => props.isAdmin,
})
const formOn = computed(() => setupQuery.data.value?.request_form.enabled === true)
const SETUP_EMAIL = { path: '/admin/setup', hash: '#setup-email' }
const SETUP_FORM = { path: '/admin/setup', hash: '#setup-request-form' }

async function copyRequestForm(): Promise<void> {
  await copy(requestFormUrl.value)
  toast.success(t('ticket-list-first-form-copied'))
}

// Stacked on a phone, each with room to tap; one wrapping row from `sm` up.
const linkClass =
  'py-2 text-sm font-medium text-accent underline-offset-4 hover:underline focus-visible:underline sm:py-0'
</script>

<template>
  <div class="flex w-full max-w-md flex-col items-center gap-4 text-center">
    <div class="flex flex-col gap-1">
      <p class="font-medium text-primary">{{ t('ticket-list-first-title') }}</p>
      <p class="text-xs text-tertiary">
        {{ props.isAdmin ? t('ticket-list-first-body-admin') : t('ticket-list-first-body') }}
        <RouterLink
          v-if="props.isAdmin"
          to="/documentation/collections/getting-started"
          class="underline underline-offset-4 hover:text-secondary"
          >{{ t('ticket-list-first-guide') }}</RouterLink
        >
      </p>
    </div>
    <div
      class="flex w-full flex-col items-center sm:flex-row sm:flex-wrap sm:justify-center sm:gap-x-6 sm:gap-y-2"
    >
      <RouterLink v-if="props.isAdmin" :to="SETUP_EMAIL" :class="linkClass">
        {{ t('ticket-list-first-connect-mailbox') }}
      </RouterLink>
      <button v-if="props.isAdmin && formOn" type="button" :class="linkClass" @click="copyRequestForm">
        {{ t('ticket-list-first-share-form') }}
      </button>
      <RouterLink v-else-if="props.isAdmin" :to="SETUP_FORM" :class="linkClass">
        {{ t('ticket-list-first-turn-on-form') }}
      </RouterLink>
      <button
        type="button"
        :class="linkClass"
        :disabled="props.creating"
        :aria-busy="props.creating || undefined"
        @click="emit('create')"
      >
        {{ t('ticket-list-first-create') }}
      </button>
    </div>
    <RouterLink
      v-if="props.isAdmin"
      to="/users"
      class="text-xs text-tertiary underline-offset-4 hover:text-secondary hover:underline"
    >
      {{ t('ticket-list-first-invite') }}
    </RouterLink>
  </div>
</template>
