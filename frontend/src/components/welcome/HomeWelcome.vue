<script setup lang="ts">
/**
 * Home in a workspace that has never had a ticket. There is no welcome in
 * front of it: this is Home, under the product's own greeting.
 *
 * Three weights, and only three:
 *   1. the first ticket: send it yourself from your own mail, or write it
 *      here. One act teaches the whole loop (a message becomes a ticket, a
 *      reply goes back) and proves the address works;
 *   2. under it, in the same card, every way a ticket arrives, each as the
 *      real address, link or source it is, with its state now;
 *   3. the rest of the workspace on the page itself, with no card: each
 *      area's name, what goes in it, its first act and where existing ones
 *      come from.
 * When the first ticket arrives while this is open it takes the lead's
 * place. Nothing is dismissed, ticked or scored.
 */
import { computed, nextTick, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useFluent } from 'fluent-vue'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import UserAvatar from '@/components/UserAvatar.vue'
import { useAuthStore } from '@/stores/auth'
import { useClipboard } from '@/composables/useClipboard'
import { useUsersDirectory } from '@/composables/useUsersDirectory'
import { button } from '@/recipes/button'
import { ticketPath } from '@/utils/ticketNumbers'
import WelcomeArea from './WelcomeArea.vue'
import { mailto, useFirstActs, useReceiving, useRequestForm, useWorkspaceAtZero } from './useWelcome'
import { ACTION, LABEL, LINE, TITLE } from './ui'

defineProps<{ greeting: string }>()

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
const auth = useAuthStore()
const { first } = useWorkspaceAtZero()
const { receiving, sends } = useReceiving()
const form = useRequestForm()
const acts = useFirstActs()
const directory = useUsersDirectory()
const { copied, copy } = useClipboard()
const formCopy = useClipboard()

const admin = computed(() => auth.isAdmin)
const owner = computed(() => auth.user?.name ?? '')
/** The lead is the round trip whenever there is an address to send to. */
const address = computed(() => receiving.value?.address ?? null)
const writing = ref(false)
const writes = computed(() => writing.value || !address.value)

const title = ref('')
const titleEl = ref<HTMLInputElement | null>(null)
async function startWriting(): Promise<void> {
  writing.value = true
  await nextTick()
  titleEl.value?.focus()
}
onMounted(async () => {
  await nextTick()
  // The cursor is already on the line when writing leads. Not on a phone,
  // where focus throws the keyboard over a page nobody has read yet.
  if (writes.value && window.matchMedia('(pointer: fine)').matches) titleEl.value?.focus({ preventScroll: true })
})
function create(): void {
  if (title.value.trim()) void acts.ticket(title.value)
}

const requester = computed(() => (first.value?.requester_uuid ? directory.getUser(first.value.requester_uuid).value : null))

// Receiving or not. The arrived ticket above is the state once one is here.
const mailState = computed(() => (address.value ? t('home-welcome-email-waiting') : t('home-welcome-email-none')))
const leadBody = computed(() =>
  sends.value === false
    ? t('home-welcome-send-body-no-reply', { address: address.value ?? '' })
    : t('home-welcome-send-body', { address: address.value ?? '' }),
)
const writeBody = computed(() => (admin.value ? t('home-welcome-write-body-admin') : t('home-welcome-write-body')))
</script>

<template>
  <div class="mx-auto flex w-full max-w-5xl flex-col gap-6 px-4 py-6 sm:px-8">
    <h1 class="text-lg font-bold tracking-tight text-primary">{{ greeting }}</h1>

    <!-- Tickets: the first one, and every way one arrives. -->
    <section class="flex flex-col overflow-hidden rounded-xl border border-default bg-surface" aria-labelledby="home-welcome-tickets">
      <header class="flex h-11 items-center gap-2 border-b border-default px-5 sm:px-8">
        <Icon name="ticket" size="sm" class="text-tertiary" />
        <h2 id="home-welcome-tickets" class="text-sm leading-snug font-semibold text-primary">{{ t('home-welcome-tickets') }}</h2>
      </header>

      <!-- It arrived: the ticket takes the lead's place. -->
      <div v-if="first" class="flex flex-col gap-3 px-5 py-6 sm:px-8" data-welcome="arrived">
        <p :class="LABEL">{{ t('home-welcome-arrived', { number: first.number }) }}</p>
        <RouterLink
          :to="ticketPath(first)"
          class="group flex min-w-0 items-center gap-3 rounded-lg border border-default px-4 py-3 hover:bg-surface-hover focus-visible:outline-2 focus-visible:outline-accent"
        >
          <span class="shrink-0 font-mono text-sm text-tertiary">#{{ first.number }}</span>
          <span class="min-w-0 flex-1 truncate text-base font-semibold text-primary">{{ first.title || t('home-welcome-untitled') }}</span>
          <UserAvatar v-if="first.requester_uuid" :uuid="first.requester_uuid" size="xs" :show-name="false" :clickable="false" class="shrink-0" />
          <Icon name="ticket" size="sm" class="shrink-0 text-tertiary group-hover:text-primary" />
        </RouterLink>
        <p :class="LINE">
          {{ requester?.email ? t('home-welcome-arrived-reply', { email: requester.email }) : t('home-welcome-arrived-reply-inside') }}
        </p>
      </div>

      <!-- The round trip: send it from your own mail. -->
      <div v-else-if="!writes" class="flex flex-col gap-4 px-5 pt-6 pb-5 sm:px-8 sm:pt-8" data-welcome="send">
        <h3 class="text-2xl leading-tight font-semibold tracking-tight text-primary sm:text-3xl">{{ t('home-welcome-send-title') }}</h3>
        <p :class="LINE" class="max-w-2xl">{{ leadBody }}</p>
        <div class="flex flex-col gap-3 sm:flex-row sm:flex-wrap sm:items-center sm:gap-x-5">
          <a :href="mailto(address!)" :class="button({ variant: 'primary', size: 'md' })" class="max-sm:w-full">
            <Icon name="email" size="sm" />
            <span class="min-w-0 truncate">{{ t('home-welcome-send-action', { address: address! }) }}</span>
          </a>
          <div class="flex flex-wrap gap-x-5 gap-y-2">
            <button type="button" :class="ACTION" @click="copy(address!)">
              <span aria-live="polite">{{ copied ? t('home-welcome-copied') : t('home-welcome-copy-address') }}</span>
            </button>
            <button type="button" :class="ACTION" @click="startWriting">{{ t('home-welcome-write-instead') }}</button>
          </div>
        </div>
        <RouterLink v-if="sends === false && admin" :to="{ name: 'admin-email-delivery' }" :class="ACTION" class="w-fit">
          {{ t('home-welcome-set-up-sending') }}
        </RouterLink>
      </div>

      <!-- Written here: for a request that came another way, or no address yet. -->
      <form v-else class="flex flex-col" data-welcome="write" @submit.prevent="create">
        <div class="flex flex-col gap-2 px-5 pt-6 pb-4 sm:px-8 sm:pt-8">
          <p v-if="!address" :class="LINE" class="max-w-2xl">{{ writeBody }}</p>
          <input
            ref="titleEl"
            v-model="title"
            type="text"
            :aria-label="t('home-welcome-title-placeholder')"
            :placeholder="t('home-welcome-title-placeholder')"
            autocomplete="off"
            class="welcome-write w-full border-0 bg-transparent p-0 text-2xl leading-tight font-semibold tracking-tight text-primary placeholder-tertiary sm:text-3xl"
          />
        </div>
        <div class="flex flex-col gap-3 border-t border-default px-5 py-3 sm:flex-row sm:items-center sm:justify-between sm:px-8">
          <p :class="LINE" class="flex flex-wrap items-center gap-x-1.5">
            <span>{{ t('home-welcome-write-opens') }}</span>
            <UserAvatar v-if="auth.user?.uuid" :uuid="auth.user.uuid" size="xs" :show-name="false" :clickable="false" />
            <span class="font-medium text-primary">{{ owner }}</span>
          </p>
          <div class="flex items-center gap-4 self-end max-sm:w-full max-sm:flex-col-reverse max-sm:items-stretch">
            <button v-if="address" type="button" :class="ACTION" class="max-sm:text-center" @click="writing = false">
              {{ t('home-welcome-send-instead') }}
            </button>
            <Button type="submit" :disabled="!title.trim()" :loading="acts.busy.value === 'ticket'">{{ t('home-welcome-create') }}</Button>
          </div>
        </div>
      </form>

      <!-- Every way a ticket gets here, each as what it is. -->
      <div class="border-t border-default bg-surface-alt px-5 py-4 sm:px-8" role="group" :aria-label="t('home-welcome-ways')">
        <div class="grid grid-cols-1 gap-x-8 gap-y-5 md:grid-cols-3">
          <div class="flex min-w-0 flex-col gap-1">
            <span :class="LABEL">{{ t('home-welcome-way-email') }}</span>
            <span :class="TITLE">{{ address ?? t('home-welcome-way-email-none') }}</span>
            <span :class="LINE" role="status">{{ mailState }}</span>
            <span v-if="admin" class="flex flex-wrap gap-x-4 gap-y-1 pt-1">
              <RouterLink v-if="!address" :to="{ name: 'admin-channels' }" :class="ACTION">{{ t('home-welcome-connect-mailbox') }}</RouterLink>
              <RouterLink v-else :to="{ name: 'admin-email-sending-domain' }" :class="ACTION">{{ t('home-welcome-own-address') }}</RouterLink>
            </span>
          </div>
          <div class="flex min-w-0 flex-col gap-1">
            <span :class="LABEL">{{ t('home-welcome-way-form') }}</span>
            <span :class="TITLE">{{ form.url.value.replace(/^https?:\/\//, '') }}</span>
            <span :class="LINE" role="status">{{ form.open.value ? t('home-welcome-form-open') : t('home-welcome-form-closed') }}</span>
            <span v-if="form.canChange.value" class="flex flex-wrap gap-x-4 gap-y-1 pt-1">
              <button type="button" :class="ACTION" :disabled="form.saving.value" @click="form.setOpen(!form.open.value)">
                {{ form.open.value ? t('home-welcome-form-close') : t('home-welcome-form-open-action') }}
              </button>
              <button v-if="form.open.value" type="button" :class="ACTION" @click="formCopy.copy(form.url.value)">
                <span aria-live="polite">{{ formCopy.copied.value ? t('home-welcome-copied') : t('home-welcome-copy-link') }}</span>
              </button>
            </span>
          </div>
          <div class="flex min-w-0 flex-col gap-1">
            <span :class="LABEL">{{ t('home-welcome-way-import') }}</span>
            <span :class="TITLE">{{ t('home-welcome-way-import-what') }}</span>
            <span :class="LINE">{{ t('home-welcome-way-import-quiet') }}</span>
            <span v-if="admin" class="flex pt-1">
              <RouterLink :to="{ name: 'admin-csv-import' }" :class="ACTION">{{ t('home-welcome-bring-tickets') }}</RouterLink>
            </span>
          </div>
        </div>
      </div>
    </section>

    <!-- The rest of the workspace, in the sidebar's order. -->
    <div class="grid grid-cols-1 gap-x-8 gap-y-7 px-5 sm:grid-cols-2 sm:px-8 lg:grid-cols-4">
      <WelcomeArea
        :title="t('home-welcome-area-projects')"
        icon="project"
        to="/projects"
        :holds="t('home-welcome-area-projects-holds')"
        :act="t('home-welcome-area-projects-act')"
        :label="t('home-welcome-area-projects-label')"
        :finish="t('home-welcome-area-projects-finish')"
        :busy="acts.busy.value === 'project'"
        @make="acts.project"
      />
      <WelcomeArea
        :title="t('home-welcome-area-assets')"
        icon="device"
        to="/assets"
        :holds="t('home-welcome-area-assets-holds')"
        :act="t('home-welcome-area-assets-act')"
        :busy="acts.busy.value === 'asset'"
        :bring="admin ? { label: t('home-welcome-area-assets-bring'), to: { name: 'admin-csv-import' } } : undefined"
        @press="acts.asset"
      />
      <WelcomeArea
        v-if="admin"
        :title="t('home-welcome-area-people')"
        icon="team"
        to="/users"
        :holds="t('home-welcome-area-people-holds')"
        :act="t('home-welcome-area-people-act')"
        :bring="{ label: t('home-welcome-area-people-bring'), to: { name: 'admin-data-import' } }"
        @press="acts.staff"
      />
      <WelcomeArea
        :title="t('home-welcome-area-docs')"
        icon="book"
        to="/documentation"
        :holds="t('home-welcome-area-docs-holds')"
        :act="t('home-welcome-area-docs-act')"
        :label="t('home-welcome-area-docs-label')"
        :finish="t('home-welcome-area-docs-finish')"
        :busy="acts.busy.value === 'page'"
        :bring="admin ? { label: t('home-welcome-area-docs-bring'), to: { name: 'admin-docs-import' } } : undefined"
        @make="acts.page"
      />
    </div>
  </div>
</template>

<style scoped>
/* The writing line has no box. The caret is the one accent on a page at rest. */
.welcome-write {
  caret-color: var(--color-accent);
}
.welcome-write:focus,
.welcome-write:focus-visible {
  outline: none;
}
</style>
