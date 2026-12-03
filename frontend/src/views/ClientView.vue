<!--
A client's page (location 1.2, P15): who they are to the workspace, then
everything that carries their name.

The reading column answers, in order: what staff should know about them
(the notes), what they hold now (one line of counts), their sites, their
open tickets, their people and their assets. The rail holds how people
join them (their mail domains, with who joined how) and the facts. On a
phone the rail folds in after the counts, where the domains still read
before the long lists.

The name, the counts and the lists paint from the sync pool. The brief
(`GET /clients/{id}/brief`) adds what the pool leaves out: the notes, the
domains and how each person came to belong. Both are cached, so a return
visit draws at once.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import * as pool from '@nosdesk/core/sync/pool'
import { clientsKeys, clientsService } from '@nosdesk/core/services/clientsService'
import type { Client, ClientBrief } from '@nosdesk/core/types/clients'
import type { Site } from '@nosdesk/core/types/places'
import { formatDate } from '@nosdesk/core/utils/dateUtils'
import { ticketRoute } from '@nosdesk/core/utils/ticketRoutes'
import AlertMessage from '@/components/common/AlertMessage.vue'
import BackButton from '@/components/common/BackButton.vue'
import Button from '@/components/common/Button.vue'
import ConfirmModal from '@/components/common/ConfirmModal.vue'
import FormTextarea from '@/components/common/FormTextarea.vue'
import Icon from '@/components/common/Icon.vue'
import LinkButton from '@/components/common/LinkButton.vue'
import MenuList, { type MenuItem } from '@/components/common/MenuList.vue'
import ResponsiveMenu from '@/components/common/ResponsiveMenu.vue'
import PageTitleSlot from '@/components/PageTitleSlot.vue'
import ClientDomainsModal from '@/components/clients/ClientDomainsModal.vue'
import ClientFormModal from '@/components/clients/ClientFormModal.vue'
import { peopleBySourceText, type Translate } from '@/components/clients/clientsModel'
import SiteFormModal from '@/components/places/SiteFormModal.vue'
import { countsText, siteTown } from '@/components/places/placesModel'
import { TEXT_ACTION } from '@/components/places/styles'
import { useClientHoldings } from '@/composables/useClientHoldings'
import { mirrorClient, useClients } from '@/composables/useClients'
import { HEADER_ACTION_SLOT_ID, useHeaderActionSlot } from '@/composables/useHeaderActionSlot'
import { useMobileDetection } from '@/composables/useMobileDetection'
import { usePageTitle } from '@/composables/usePageTitle'
import { usePlaces } from '@/composables/usePlaces'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { useAuthStore } from '@/stores/auth'
import { assetStatusLabel } from '@/utils/assetStatusMeta'
import { extractErrorMessage, isNotFoundError } from '@/utils/errors'

const props = defineProps<{ id: string }>()

const router = useRouter()
const { $t } = useFluent()
const t = $t as Translate
const auth = useAuthStore()
const queryCache = useWorkspaceQueryCache()
const { isOff } = useWorkspaceFeatures()
const placesOff = computed(() => isOff('places'))
// The rail folds into the column below `lg`, as on a site's page.
const { isMobile: narrow } = useMobileDetection('lg')
// Below `sm` the app bar carries the back arrow and the page's actions.
const { isMobile: phoneBar } = useMobileDetection('sm')
const { byId } = useClients()
const holdings = useClientHoldings()
const places = usePlaces(() => !placesOff.value)

const canEdit = computed(() => auth.isTechnician)
const clientId = computed(() => Number(props.id))
useHeaderActionSlot(() => phoneBar.value && canEdit.value)

// ---- The client -------------------------------------------------------------

const briefQuery = useWorkspaceQuery({
  key: () => clientsKeys.brief(clientId.value),
  query: (): Promise<ClientBrief> => clientsService.getBrief(clientId.value),
})
const brief = computed(() => briefQuery.data.value ?? null)
const row = computed(() => byId.value.get(clientId.value) ?? null)
const missing = computed(() => !row.value && briefQuery.error.value != null && isNotFoundError(briefQuery.error.value))

const client = computed<Client | null>(() => brief.value?.client ?? null)
const name = computed(() => row.value?.name ?? client.value?.name ?? '')
const code = computed(() => row.value?.code ?? client.value?.code ?? null)
const archived = computed(() => !!(row.value?.archived_at ?? client.value?.archived_at))
usePageTitle({ title: () => name.value || null })

// ---- What carries its name --------------------------------------------------

const mine = <T extends { client_id?: number | null }>(rows: readonly T[]): T[] =>
  rows.filter((r) => r.client_id === clientId.value)

const sites = computed(() =>
  mine(places.sites.value)
    .filter((s) => !s.archived_at)
    .sort((a, b) => a.name.localeCompare(b.name) || a.id - b.id)
    .map((s) => ({
      id: s.id,
      name: s.name,
      sub: [siteTown(s, t), countsText(places.counts.value.sites.get(s.id), t)].filter(Boolean).join(' · '),
    })),
)

const people = computed(() =>
  mine(holdings.people.value)
    .filter((p) => !p.deleted_at)
    .sort((a, b) => a.name.localeCompare(b.name)),
)
const assets = computed(() => mine(holdings.assets.value).sort((a, b) => a.name.localeCompare(b.name)))
const tickets = computed(() =>
  mine(holdings.openTickets.value)
    .sort((a, b) => b.number - a.number)
    .map((ticket) => ({
      id: ticket.id,
      number: ticket.number,
      title: ticket.title,
      who: ticket.assignee_uuid ? (pool.get<{ name?: string }>('user', ticket.assignee_uuid)?.name ?? '') : '',
    })),
)

const ROWS_MAX = 50
const showAll = ref<Record<string, boolean>>({})
function capped<T>(key: string, list: T[]): T[] {
  return showAll.value[key] ? list : list.slice(0, ROWS_MAX)
}

/** The counts line: each count scrolls to its list. */
const hereNow = computed(() => {
  const parts: { key: string; text: string; anchor: string }[] = []
  const count = {
    sites: placesOff.value ? 0 : sites.value.length,
    people: people.value.length,
    assets: assets.value.length,
    openTickets: tickets.value.length,
  }
  if (count.sites) parts.push({ key: 'sites', text: t('clients-count-sites', { count: count.sites }), anchor: 'client-sites' })
  if (count.openTickets) parts.push({ key: 'tickets', text: t('places-count-open-tickets', { count: count.openTickets }), anchor: 'client-tickets' })
  if (count.people) parts.push({ key: 'people', text: t('clients-count-people', { count: count.people }), anchor: 'client-people' })
  if (count.assets) parts.push({ key: 'assets', text: t('places-count-assets', { count: count.assets }), anchor: 'client-assets' })
  return parts
})
const holdsNothing = computed(() => hereNow.value.length === 0)

function scrollTo(anchor: string): void {
  document.getElementById(anchor)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

// ---- Domains and facts ------------------------------------------------------

const domains = computed(() => brief.value?.domains ?? [])
const joinedHow = computed(() => peopleBySourceText(brief.value?.counts.people_by_source, t))

const facts = computed(() => {
  const out: { key: string; label: string; value: string }[] = []
  if (code.value) out.push({ key: 'code', label: t('clients-fact-code'), value: code.value })
  const c = client.value
  if (c?.external_ref) out.push({ key: 'ref', label: t('clients-fact-external-ref'), value: c.external_ref })
  if (c?.source === 'import') out.push({ key: 'source', label: t('clients-fact-source'), value: t('clients-fact-source-import') })
  if (c?.created_at) out.push({ key: 'added', label: t('clients-fact-added'), value: formatDate(c.created_at, 'date') })
  return out
})

// ---- Notes ------------------------------------------------------------------

const notes = computed(() => client.value?.notes ?? null)
const editingNotes = ref(false)
const notesDraft = ref('')
const notesSaving = ref(false)
const notesError = ref<string | null>(null)

function editNotes(): void {
  notesDraft.value = notes.value ?? ''
  notesError.value = null
  editingNotes.value = true
}

async function saveNotes(): Promise<void> {
  notesSaving.value = true
  notesError.value = null
  try {
    const saved = await clientsService.updateClient(clientId.value, { notes: notesDraft.value.trim() || null })
    afterWrite(saved)
    editingNotes.value = false
  } catch (e) {
    notesError.value = extractErrorMessage(e, t('clients-save-failed'))
  } finally {
    notesSaving.value = false
  }
}

// ---- Editing ----------------------------------------------------------------

const formOpen = ref(false)
const domainsOpen = ref(false)
const siteOpen = ref(false)
const confirmArchive = ref(false)
const acting = ref(false)
const actionError = ref<string | null>(null)

const menuOpen = ref(false)
const menuTrigger = ref<HTMLElement | null>(null)
const menuAnchor = computed(() => ({ type: 'element' as const, element: () => menuTrigger.value }))
const menuItems = computed<MenuItem[]>(() => [
  { id: 'edit', label: t('clients-menu-edit'), icon: 'rename' },
  { id: 'domains', label: t('clients-menu-domains'), icon: 'email' },
  archived.value
    ? { id: 'restore', label: t('clients-menu-restore'), icon: 'restore' }
    : { id: 'archive', label: t('clients-menu-archive'), icon: 'archive' },
])

function onMenu(id: string): void {
  menuOpen.value = false
  if (id === 'edit') formOpen.value = true
  else if (id === 'domains') domainsOpen.value = true
  else if (id === 'archive') confirmArchive.value = true
  else if (id === 'restore') void act(() => clientsService.restoreClient(clientId.value))
}

function afterWrite(saved: Client): void {
  mirrorClient(saved)
  queryCache.setQueryData(clientsKeys.client(saved.id), saved)
  void queryCache.invalidateQueries({ key: clientsKeys.all })
}

async function act(work: () => Promise<Client>): Promise<void> {
  acting.value = true
  actionError.value = null
  try {
    afterWrite(await work())
  } catch (e) {
    actionError.value = extractErrorMessage(e, t('clients-save-failed'))
  } finally {
    acting.value = false
    confirmArchive.value = false
  }
}

function onSaved(saved: Client): void {
  formOpen.value = false
  afterWrite(saved)
}

function onSiteSaved(site: Site): void {
  siteOpen.value = false
  void router.push(`/places/${site.id}`)
}
</script>

<template>
  <div v-if="missing" class="flex flex-col items-start gap-3 p-6 sm:p-10" data-testid="client-missing">
    <h1 class="text-lg font-semibold text-primary">{{ $t('clients-missing-title') }}</h1>
    <p class="text-sm text-secondary">{{ $t('clients-missing-body') }}</p>
    <LinkButton to="/clients" variant="secondary" size="sm">{{ $t('clients-title') }}</LinkButton>
  </div>

  <div v-else class="flex flex-col" data-testid="client-view">
    <PageTitleSlot class="mx-2.5 mt-3" />

    <!-- Top bar: back and the actions. On a phone the app bar has the back
         arrow, and the actions go in its trailing slot: no row for a lone
         control. -->
    <div v-if="!phoneBar" class="mx-auto flex w-full max-w-8xl items-center justify-between gap-3 px-4 pt-4 sm:px-6">
      <BackButton fallback-route="/clients" :label="$t('clients-title')" compact />
      <button
        v-if="canEdit"
        ref="menuTrigger"
        type="button"
        class="inline-flex items-center justify-center rounded-md p-1.5 text-secondary transition-colors hover:bg-surface-hover hover:text-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        :class="{ 'bg-surface-hover text-primary': menuOpen }"
        :aria-label="$t('clients-menu')"
        :title="$t('clients-menu')"
        data-testid="client-menu"
        @click="menuOpen = !menuOpen"
      >
        <Icon name="more" size="md" />
      </button>
    </div>
    <Teleport v-else-if="canEdit" :to="`#${HEADER_ACTION_SLOT_ID}`" defer>
      <button
        ref="menuTrigger"
        type="button"
        class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-md text-secondary transition-colors hover:bg-surface-hover hover:text-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        :class="{ 'bg-surface-hover text-primary': menuOpen }"
        :aria-label="$t('clients-menu')"
        data-testid="client-menu"
        @click="menuOpen = !menuOpen"
      >
        <Icon name="more" size="md" />
      </button>
    </Teleport>
    <ResponsiveMenu
      :open="menuOpen"
      :anchor="menuAnchor"
      :title="$t('clients-menu')"
      placement="bottom-end"
      role="menu"
      :auto-focus="false"
      popover-class="bg-surface border border-default rounded-lg shadow-lg py-1 min-w-[200px]"
      @close="menuOpen = false"
    >
      <MenuList :items="menuItems" @select="onMenu" />
    </ResponsiveMenu>

    <div class="mx-auto flex w-full max-w-8xl flex-col gap-6 px-4 py-4 sm:px-6 lg:flex-row lg:items-start">
      <!-- The reading column. -->
      <div class="flex min-w-0 flex-1 flex-col gap-6">
        <AlertMessage v-if="actionError" type="error" :message="actionError" />
        <p v-if="archived" class="text-sm text-secondary" data-testid="client-archived">{{ $t('clients-archived-note') }}</p>

        <!-- 1. What staff should know. Never sent to a requester. -->
        <section v-if="notes || (canEdit && brief)" class="flex flex-col gap-2" :aria-label="$t('clients-form-notes')" data-testid="client-notes">
          <form v-if="editingNotes" class="flex max-w-prose flex-col gap-2" @submit.prevent="saveNotes">
            <AlertMessage v-if="notesError" type="error" :message="notesError" />
            <FormTextarea v-model="notesDraft" :aria-label="$t('clients-form-notes')" :description="$t('clients-form-notes-hint')" :rows="3" :max-rows="10" autofocus />
            <div class="flex items-center gap-2">
              <Button type="submit" size="sm" :loading="notesSaving">{{ $t('common-save') }}</Button>
              <Button size="sm" variant="ghost" @click="editingNotes = false">{{ $t('common-cancel') }}</Button>
            </div>
          </form>
          <div v-else-if="notes" class="flex items-start justify-between gap-4">
            <p class="max-w-prose whitespace-pre-line text-sm text-primary [overflow-wrap:anywhere] max-sm:text-base">{{ notes }}</p>
            <button v-if="canEdit" type="button" class="shrink-0 text-sm" :class="TEXT_ACTION" @click="editNotes">{{ $t('common-edit') }}</button>
          </div>
          <button v-else type="button" class="self-start text-sm max-sm:text-base" :class="TEXT_ACTION" data-testid="client-notes-add" @click="editNotes">
            {{ $t('clients-notes-add') }}
          </button>
        </section>

        <!-- 2. What it holds now. -->
        <section class="flex flex-col gap-0.5" data-testid="client-counts">
          <p v-if="hereNow.length" class="text-sm text-primary max-sm:text-base">
            <template v-for="(part, i) in hereNow" :key="part.key">
              <span v-if="i > 0" class="text-tertiary" aria-hidden="true"> · </span>
              <a :href="`#${part.anchor}`" class="hover:underline" @click.prevent="scrollTo(part.anchor)">{{ part.text }}</a>
            </template>
          </p>
          <p v-else-if="holdsNothing" class="text-sm text-secondary max-sm:text-base">{{ $t('clients-holds-nothing-long') }}</p>
        </section>

        <!-- The rail's content, folded in on a narrow screen. -->
        <template v-if="narrow">
          <section class="flex flex-col gap-1.5" aria-labelledby="client-domains-title-narrow" data-testid="client-domains-section">
            <div class="flex items-center justify-between gap-3">
              <h2 id="client-domains-title-narrow" class="text-sm font-semibold text-primary">{{ $t('clients-domains-heading') }}</h2>
              <button v-if="canEdit" type="button" class="text-sm" :class="TEXT_ACTION" @click="domainsOpen = true">{{ domains.length ? $t('common-edit') : $t('clients-domains-add-short') }}</button>
            </div>
            <p v-if="domains.length" class="text-base text-primary [overflow-wrap:anywhere]">{{ domains.join(', ') }}</p>
            <p class="text-sm text-secondary">{{ domains.length ? $t('clients-domains-rule') : $t('clients-domains-empty') }}</p>
            <p v-if="joinedHow" class="text-sm text-secondary">{{ joinedHow }}</p>
          </section>
        </template>

        <!-- 3. Its sites. -->
        <section v-if="!placesOff" id="client-sites" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="client-sites-title">
          <div class="flex items-center justify-between gap-3">
            <h2 id="client-sites-title" class="text-sm font-semibold text-primary">{{ $t('clients-sites') }}</h2>
            <button v-if="canEdit && !archived" type="button" class="text-sm" :class="TEXT_ACTION" data-testid="client-add-site" @click="siteOpen = true">{{ $t('clients-add-site') }}</button>
          </div>
          <ul v-if="sites.length" class="flex flex-col divide-y divide-default rounded-lg border border-default bg-surface" data-testid="client-sites">
            <li v-for="site in sites" :key="site.id">
              <RouterLink :to="`/places/${site.id}`" class="flex min-h-11 items-center gap-3 px-3 py-2 hover:bg-surface-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent">
                <span class="flex min-w-0 flex-1 flex-col">
                  <span class="truncate text-sm font-medium text-primary max-sm:text-base">{{ site.name }}</span>
                  <span v-if="site.sub" class="truncate text-xs text-secondary max-sm:text-sm">{{ site.sub }}</span>
                </span>
                <Icon name="chevronRight" size="xs" class="shrink-0 text-tertiary" aria-hidden="true" />
              </RouterLink>
            </li>
          </ul>
          <p v-else class="text-sm text-secondary">{{ $t('clients-sites-empty') }}</p>
        </section>

        <!-- 4. Its open tickets. -->
        <section v-if="tickets.length" id="client-tickets" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="client-tickets-title">
          <h2 id="client-tickets-title" class="text-sm font-semibold text-primary">{{ $t('places-open-tickets') }}</h2>
          <ul class="flex flex-col divide-y divide-default rounded-lg border border-default bg-surface" data-testid="client-tickets">
            <li v-for="ticket in capped('tickets', tickets)" :key="ticket.id" class="flex flex-col gap-x-3 px-3 py-2 text-sm sm:flex-row sm:items-baseline">
              <span class="hidden w-12 shrink-0 tabular-nums text-secondary sm:block">#{{ ticket.number }}</span>
              <RouterLink :to="ticketRoute(ticket.number)" class="min-w-0 flex-1 font-medium text-primary hover:underline max-sm:text-base sm:truncate">{{ ticket.title }}</RouterLink>
              <span class="shrink-0 text-secondary sm:hidden">{{ [`#${ticket.number}`, ticket.who].filter(Boolean).join(' · ') }}</span>
              <span class="hidden w-36 shrink-0 truncate text-secondary sm:block">{{ ticket.who }}</span>
            </li>
          </ul>
          <button v-if="!showAll.tickets && tickets.length > ROWS_MAX" type="button" class="self-start text-sm" :class="TEXT_ACTION" @click="showAll.tickets = true">{{ $t('clients-show-all', { count: tickets.length }) }}</button>
        </section>

        <!-- 5. Its people. -->
        <section v-if="people.length" id="client-people" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="client-people-title">
          <h2 id="client-people-title" class="text-sm font-semibold text-primary">{{ $t('clients-people') }}</h2>
          <ul class="flex flex-col divide-y divide-default rounded-lg border border-default bg-surface" data-testid="client-people">
            <li v-for="person in capped('people', people)" :key="person.uuid" class="flex flex-col gap-x-3 px-3 py-2 text-sm sm:flex-row sm:items-baseline">
              <RouterLink :to="`/users/${person.uuid}`" class="font-medium text-primary hover:underline max-sm:text-base sm:w-56 sm:shrink-0 sm:truncate">{{ person.name }}</RouterLink>
              <span v-if="person.email" class="min-w-0 truncate text-secondary">{{ person.email }}</span>
            </li>
          </ul>
          <button v-if="!showAll.people && people.length > ROWS_MAX" type="button" class="self-start text-sm" :class="TEXT_ACTION" @click="showAll.people = true">{{ $t('clients-show-all', { count: people.length }) }}</button>
        </section>

        <!-- 6. Its assets: whose equipment, wherever it stands. -->
        <section v-if="assets.length" id="client-assets" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="client-assets-title">
          <h2 id="client-assets-title" class="text-sm font-semibold text-primary">{{ $t('places-assets') }}</h2>
          <ul class="flex flex-col divide-y divide-default rounded-lg border border-default bg-surface" data-testid="client-assets">
            <li v-for="asset in capped('assets', assets)" :key="asset.id" class="flex flex-col gap-x-3 px-3 py-2 text-sm sm:flex-row sm:items-baseline">
              <RouterLink :to="`/assets/${asset.id}`" class="text-primary hover:underline max-sm:text-base sm:w-56 sm:shrink-0 sm:truncate">{{ asset.name }}</RouterLink>
              <span class="text-secondary sm:hidden">{{ [asset.asset_tag, assetStatusLabel($t, asset.status)].filter(Boolean).join(' · ') }}</span>
              <span class="hidden w-28 shrink-0 truncate tabular-nums text-secondary sm:block">{{ asset.asset_tag }}</span>
              <span class="hidden min-w-0 flex-1 text-secondary sm:block">{{ assetStatusLabel($t, asset.status) }}</span>
            </li>
          </ul>
          <button v-if="!showAll.assets && assets.length > ROWS_MAX" type="button" class="self-start text-sm" :class="TEXT_ACTION" @click="showAll.assets = true">{{ $t('clients-show-all', { count: assets.length }) }}</button>
        </section>

        <dl v-if="narrow && facts.length" class="flex flex-col gap-1.5 text-sm">
          <div v-for="fact in facts" :key="fact.key" class="flex gap-3">
            <dt class="w-32 shrink-0 text-secondary">{{ fact.label }}</dt>
            <dd class="min-w-0 text-primary [overflow-wrap:anywhere]">{{ fact.value }}</dd>
          </div>
        </dl>
      </div>

      <!-- The rail: how people join, and the facts. -->
      <aside v-if="!narrow" class="flex w-[320px] shrink-0 flex-col gap-5" data-testid="client-rail">
        <section class="flex flex-col gap-1.5" aria-labelledby="client-domains-title" data-testid="client-domains-section">
          <div class="flex items-center justify-between gap-3">
            <h2 id="client-domains-title" class="text-sm font-semibold text-primary">{{ $t('clients-domains-heading') }}</h2>
            <button v-if="canEdit" type="button" class="text-sm" :class="TEXT_ACTION" data-testid="client-domains-edit" @click="domainsOpen = true">{{ domains.length ? $t('common-edit') : $t('clients-domains-add-short') }}</button>
          </div>
          <ul v-if="domains.length" class="flex flex-col gap-0.5 text-sm text-primary">
            <li v-for="domain in domains" :key="domain" class="[overflow-wrap:anywhere]">{{ domain }}</li>
          </ul>
          <p class="text-xs text-secondary">{{ domains.length ? $t('clients-domains-rule') : $t('clients-domains-empty') }}</p>
          <p v-if="joinedHow" class="text-xs text-secondary">{{ joinedHow }}</p>
        </section>

        <dl v-if="facts.length" class="flex flex-col gap-1.5 text-sm">
          <div v-for="fact in facts" :key="fact.key" class="flex gap-3">
            <dt class="w-36 shrink-0 text-secondary">{{ fact.label }}</dt>
            <dd class="min-w-0 text-primary [overflow-wrap:anywhere]">{{ fact.value }}</dd>
          </div>
        </dl>
      </aside>
    </div>

    <ClientFormModal :show="formOpen" :client="client" @close="formOpen = false" @saved="onSaved" />
    <ClientDomainsModal
      :show="domainsOpen"
      :client-id="clientId"
      :client-name="name"
      :domains="domains"
      :archived="archived"
      @close="domainsOpen = false"
    />
    <SiteFormModal :show="siteOpen" :client-id="clientId" @close="siteOpen = false" @saved="onSiteSaved" />
    <ConfirmModal
      :show="confirmArchive"
      :title="$t('clients-archive-title', { name })"
      :message="$t('clients-archive-body')"
      :confirm-label="$t('clients-menu-archive')"
      :loading="acting"
      @confirm="act(() => clientsService.archiveClient(clientId))"
      @close="confirmArchive = false"
    />
  </div>
</template>
