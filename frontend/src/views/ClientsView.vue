<!--
Clients: the organisations the workspace serves (location 1.2, P15), each
with what it holds.

A client is a label on sites, people, assets and tickets, never a level a
person has to set up first. So the list counts what carries each label,
straight from the sync pool, and a row opens the client's page. Find
filters by name or code as you type; archived clients sit behind a quiet
toggle at the foot, as archived sites do in Places.

With no client yet, the page says what a client is and what the first one
changes (decision A8), and offers one action. Staff only: the route says
so, and a requester's pool holds no other client.
-->
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import type { Client } from '@nosdesk/core/types/clients'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import ClientFormModal from '@/components/clients/ClientFormModal.vue'
import { clientCountsText, filterClients, type Translate } from '@/components/clients/clientsModel'
import { TEXT_ACTION } from '@/components/places/styles'
import { useClientHoldings } from '@/composables/useClientHoldings'
import { useClients } from '@/composables/useClients'
import { usePageCreateAction } from '@/composables/usePageCreateAction'
import { useAuthStore } from '@/stores/auth'

const route = useRoute()
const router = useRouter()
const { $t } = useFluent()
const t = $t as Translate
const auth = useAuthStore()
const { all } = useClients()
const { counts } = useClientHoldings()

const canEdit = computed(() => auth.isTechnician)

const query = ref('')
const showArchived = ref(false)
const archivedCount = computed(() => all.value.filter((c) => c.archived_at).length)
const shown = computed(() => filterClients(all.value, query.value, showArchived.value))
const noMatch = computed(() => query.value.trim() !== '' && shown.value.length === 0)

const rows = computed(() =>
  shown.value.map((client) => {
    const count = counts.value.get(client.id)
    return {
      id: client.id,
      name: client.name,
      code: client.code,
      archived: !!client.archived_at,
      sites: count?.sites ?? 0,
      people: count?.people ?? 0,
      assets: count?.assets ?? 0,
      openTickets: count?.openTickets ?? 0,
      summary: clientCountsText(count, t),
    }
  }),
)

const formOpen = ref(false)
usePageCreateAction(() => {
  if (canEdit.value) formOpen.value = true
})

// Places' "Add a client" comes here with `?add=1`: the form opens at once,
// over the page that says what a client is.
onMounted(() => {
  if (route.query.add === '1' && canEdit.value) {
    formOpen.value = true
    void router.replace({ query: {} })
  }
})

function onSaved(client: Client): void {
  formOpen.value = false
  void router.push(`/clients/${client.id}`)
}
</script>

<template>
  <div class="flex flex-col" data-testid="clients-view">
    <div class="mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-4 sm:px-6 sm:py-6">
      <!-- No client yet: what one is, what the first changes, one action. -->
      <section v-if="all.length === 0" class="flex max-w-prose flex-col items-start gap-3 py-2" data-testid="clients-empty">
        <h2 class="text-base font-semibold text-primary">{{ $t('clients-empty-title') }}</h2>
        <p class="text-sm text-secondary max-sm:text-base">{{ $t('clients-empty-body') }}</p>
        <p class="text-sm text-secondary max-sm:text-base">{{ $t('clients-first-note') }}</p>
        <Button v-if="canEdit" size="sm" icon="add" class="mt-1" data-testid="clients-add" @click="formOpen = true">{{ $t('clients-add') }}</Button>
      </section>

      <template v-else>
        <FormInput
          v-model="query"
          type="search"
          size="sm"
          class="sm:max-w-xs"
          :placeholder="$t('clients-find')"
          :aria-label="$t('clients-find')"
          data-testid="clients-find"
        />

        <p v-if="noMatch" class="text-sm text-secondary max-sm:text-base" data-testid="clients-no-match">
          {{ $t('clients-find-none', { query: query.trim() }) }}
        </p>

        <div v-else class="overflow-hidden rounded-lg border border-default bg-surface" data-testid="clients-list">
          <!-- Column heads, from `sm` up. -->
          <div
            class="hidden grid-cols-[minmax(0,1fr)_4.5rem_4.5rem_4.5rem_6.5rem_1rem] items-center gap-x-4 border-b border-default px-4 py-2 text-xs font-medium text-secondary sm:grid"
            aria-hidden="true"
          >
            <span>{{ $t('clients-col-name') }}</span>
            <span class="text-right">{{ $t('clients-col-sites') }}</span>
            <span class="text-right">{{ $t('clients-col-people') }}</span>
            <span class="text-right">{{ $t('clients-col-assets') }}</span>
            <span class="text-right">{{ $t('clients-col-open-tickets') }}</span>
            <span />
          </div>
          <ul class="flex flex-col divide-y divide-default">
            <li v-for="row in rows" :key="row.id">
              <RouterLink
                :to="`/clients/${row.id}`"
                class="grid min-h-11 grid-cols-[minmax(0,1fr)_1rem] items-center gap-x-4 px-4 py-2.5 transition-colors hover:bg-surface-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent sm:grid-cols-[minmax(0,1fr)_4.5rem_4.5rem_4.5rem_6.5rem_1rem] sm:py-2"
                data-testid="clients-row"
              >
                <span class="flex min-w-0 flex-col">
                  <span class="flex min-w-0 items-baseline gap-2">
                    <span class="truncate text-sm font-medium max-sm:text-base" :class="row.archived ? 'text-secondary' : 'text-primary'">{{ row.name }}</span>
                    <span v-if="row.code" class="shrink-0 text-xs tabular-nums text-tertiary">{{ row.code }}</span>
                    <span v-if="row.archived" class="shrink-0 text-xs text-tertiary">{{ $t('places-archived') }}</span>
                  </span>
                  <span class="text-sm text-secondary sm:hidden">{{ row.summary || $t('clients-holds-nothing') }}</span>
                </span>
                <span class="hidden text-right text-sm tabular-nums sm:block" :class="row.sites ? 'text-primary' : 'text-tertiary'">{{ row.sites }}</span>
                <span class="hidden text-right text-sm tabular-nums sm:block" :class="row.people ? 'text-primary' : 'text-tertiary'">{{ row.people }}</span>
                <span class="hidden text-right text-sm tabular-nums sm:block" :class="row.assets ? 'text-primary' : 'text-tertiary'">{{ row.assets }}</span>
                <span class="hidden text-right text-sm tabular-nums sm:block" :class="row.openTickets ? 'text-primary' : 'text-tertiary'">{{ row.openTickets }}</span>
                <Icon name="chevronRight" size="xs" class="text-tertiary" aria-hidden="true" />
              </RouterLink>
            </li>
          </ul>
        </div>

        <div v-if="archivedCount > 0" class="text-sm max-sm:text-base">
          <button type="button" :class="TEXT_ACTION" :aria-pressed="showArchived" data-testid="clients-archived-toggle" @click="showArchived = !showArchived">
            {{ showArchived ? $t('clients-hide-archived') : $t('clients-show-archived', { count: archivedCount }) }}
          </button>
        </div>
      </template>
    </div>

    <ClientFormModal :show="formOpen" @close="formOpen = false" @saved="onSaved" />
  </div>
</template>
