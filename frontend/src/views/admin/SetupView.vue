<script setup lang="ts">
/**
 * Setup: how the workspace is set up, read in a few seconds. Email and
 * Notifications come first and carry their settings line by line, because
 * they are the two places a quiet failure loses work; the rest are one value
 * each. Every line is a fact the server read, and each section has a way in.
 * The order and layout never change.
 *
 * One read (`GET /api/admin/setup`), cache-first: a second visit paints from
 * the last answer while it refreshes.
 *
 * Seams: "Needs a look" (05 section 4, O7) goes above Email and exists only
 * when it has something in it. The welcome (release decision 22) is Home, not
 * this page; nothing here links to it or depends on it.
 */
import { computed, nextTick, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { RouterLink, useRoute } from 'vue-router'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { setupService } from '@nosdesk/core/services/setupService'
import { useDateStore } from '@nosdesk/core/stores/dateStore'
import { formatRelativeTime } from '@nosdesk/core/utils/dateUtils'
import { isTauriRuntime } from '@/platform'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Icon from '@/components/common/Icon.vue'
import SetupItems from '@/components/admin/setup/SetupItems.vue'
import {
  SETUP_LINKS,
  emailItems,
  emailStatus,
  notificationItems,
  routingDetail,
  setupRows,
} from '@/components/admin/setup/setupRows'
import { SETUP_KEY } from '@/components/admin/setup/setupQuery'

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)
const dateStore = useDateStore()

const setupQuery = useWorkspaceQuery({
  key: SETUP_KEY,
  query: () => setupService.get(),
})
const state = computed(() => setupQuery.data.value ?? null)
const locale = computed(() => dateStore.locale ?? undefined)

const email = computed(() => (state.value ? emailItems(state.value, t) : []))
const routing = computed(() => (state.value ? routingDetail(state.value, t) : null))
const status = computed(() => (state.value ? emailStatus(state.value, t) : ''))
const notifications = computed(() => (state.value ? notificationItems(state.value, t, locale.value) : []))
const rows = computed(() =>
  state.value ? setupRows(state.value, t, { locale: locale.value, inApp: isTauriRuntime() }) : [],
)
const checked = computed(() => (state.value ? formatRelativeTime(state.value.checked_at) : ''))

// A link into one section (`/admin/setup#setup-email`, from the first-ticket
// screen) lands on it and marks it, once the rows are drawn.
const route = useRoute()
const target = computed(() => route.hash.replace(/^#/, ''))
watch(
  [state, target],
  async ([s, id]) => {
    if (!s || !id) return
    await nextTick()
    document.getElementById(id)?.scrollIntoView?.({ block: 'start' })
  },
  { immediate: true },
)
const marked = (id: string) => (target.value === id ? 'border-strong' : 'border-default')

const CARD = 'rounded-xl border bg-surface'
const TITLE = 'text-base leading-snug font-medium text-primary [overflow-wrap:anywhere]'
const LINE = 'text-sm leading-[1.45] text-secondary [overflow-wrap:anywhere]'
const LINK = 'self-start text-sm leading-[1.45] font-medium text-accent hover:underline [overflow-wrap:anywhere]'
</script>

<template>
  <div class="flex-1">
    <div class="mx-auto flex w-full max-w-3xl flex-col gap-3 px-4 py-4 sm:px-6">
      <h1 class="text-xl font-bold text-primary sm:text-2xl">{{ $t('setup-title') }}</h1>

      <AlertMessage
        v-if="setupQuery.error.value && !state"
        type="error"
        :message="$t('setup-load-error')"
      />

      <template v-if="state">
        <!-- An untouched workspace: one line for the person who is switching. -->
        <p v-if="state.untouched" :class="LINE" data-test="setup-bring-it">
          {{ $t('setup-switching') }}
          <RouterLink :to="SETUP_LINKS.imports" class="font-medium text-accent hover:underline">
            {{ $t('setup-switching-link') }}
          </RouterLink>
        </p>

        <section id="setup-email" :class="[CARD, marked('setup-email')]" data-test="setup-email">
          <RouterLink
            :to="SETUP_LINKS.email"
            class="flex w-full flex-col gap-2.5 rounded-xl px-4 py-3.5 hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none"
          >
            <span class="flex w-full items-center gap-3">
              <h2 class="min-w-0 flex-1" :class="TITLE">{{ $t('setup-email-title') }}</h2>
              <Icon name="chevronRight" class="shrink-0 text-tertiary" />
            </span>
            <SetupItems :items="email" />
            <span :class="LINE" data-test="setup-email-status">{{ status }}</span>
          </RouterLink>
          <!-- Where new requests go: each rule links to itself, so this sits
               outside the card's own link. -->
          <div
            v-if="routing"
            class="flex flex-col gap-1.5 border-t border-default px-4 py-3"
            data-test="setup-routing"
          >
            <ul v-if="routing.rules.length > 0" class="flex flex-col gap-1.5">
              <li v-for="rule in routing.rules" :key="rule.to" class="flex flex-col gap-0.5">
                <RouterLink :to="rule.to" :class="LINK" data-test="setup-routing-rule">
                  {{ rule.text }}
                </RouterLink>
                <RouterLink
                  v-if="rule.failure"
                  :to="rule.failure.to"
                  class="flex items-start gap-1.5 text-sm leading-[1.45] text-status-warning hover:underline [overflow-wrap:anywhere]"
                  data-test="setup-routing-failure"
                >
                  <Icon name="warning" size="xs" class="mt-[0.2em] shrink-0" />
                  <span>{{ rule.failure.text }}</span>
                </RouterLink>
              </li>
            </ul>
            <RouterLink
              v-for="trial in routing.trying"
              :key="trial.to"
              :to="trial.to"
              :class="LINE"
              class="hover:underline"
              data-test="setup-routing-trying"
            >
              {{ trial.text }}
            </RouterLink>
            <p v-if="routing.told" :class="LINE" data-test="setup-routing-told">{{ routing.told }}</p>
            <RouterLink v-if="routing.link" :to="routing.link.to" :class="LINK" data-test="setup-routing-link">
              {{ routing.link.text }}
            </RouterLink>
            <p :class="LINE" data-test="setup-routing-undo">{{ routing.undo }}</p>
          </div>
        </section>

        <section
          id="setup-notifications"
          :class="[CARD, marked('setup-notifications')]"
          data-test="setup-notifications"
        >
          <RouterLink
            :to="SETUP_LINKS.notifications"
            class="flex w-full flex-col gap-2.5 rounded-xl px-4 py-3.5 hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none"
          >
            <span class="flex w-full items-center gap-3">
              <h2 class="min-w-0 flex-1" :class="TITLE">{{ $t('setup-notifications-title') }}</h2>
              <Icon name="chevronRight" class="shrink-0 text-tertiary" />
            </span>
            <SetupItems :items="notifications" />
          </RouterLink>
        </section>

        <ul class="flex flex-col divide-y divide-default overflow-hidden border-default" :class="CARD">
          <li
            v-for="row in rows"
            :id="`setup-${row.id}`"
            :key="row.id"
            :class="target === `setup-${row.id}` ? 'bg-surface-alt' : ''"
            :data-test="`setup-row-${row.id}`"
          >
            <component
              :is="row.to ? RouterLink : 'div'"
              v-bind="row.to ? { to: row.to } : {}"
              class="flex w-full items-center gap-3 px-4 py-3"
              :class="row.to ? 'hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent focus-visible:outline-none' : ''"
            >
              <span class="flex min-w-0 flex-1 flex-wrap items-baseline justify-between gap-x-4 gap-y-0.5">
                <span :class="TITLE">{{ row.title }}</span>
                <span :class="LINE" data-test="setup-row-value">{{ row.value }}</span>
              </span>
              <Icon v-if="row.to" name="chevronRight" class="shrink-0 text-tertiary" />
            </component>
          </li>
        </ul>

        <p class="text-xs text-tertiary">{{ $t('setup-checked', { when: checked }) }}</p>
      </template>
    </div>
  </div>
</template>
