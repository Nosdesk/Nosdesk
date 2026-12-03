<!--
A site's page, and the same page narrowed to a location inside it.

It answers four questions in a fixed order, the order a technician in a car
park needs them: where it is, how to get in, what is here now, what
happened here. On desktop the map, the facts and the Inside tree sit in a
rail beside that reading column; on a phone they fold into the one column
in the same order, the map first.

A location is this page with the location in the path (`/places/3/9`): one
route record, so choosing a location in the Inside tree narrows the page
without swapping it for another.

The name, the address and the lists paint from the sync pool. The brief
(`GET /places/sites/{id}/brief`, or a location's) adds what the pool leaves
out: the notes, a home's address, the pin's precision, the maps links and
the stand-ins. Both are cached, so a return visit draws at once.
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import * as pool from '@nosdesk/core/sync/pool'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import type { PlaceBrief, Site } from '@nosdesk/core/types/places'
import { MAX_DATA_ZOOM, type LatLon } from '@nosdesk/core/utils/mapTiles'
import { ticketRoute } from '@nosdesk/core/utils/ticketRoutes'
import PageTitleSlot from '@/components/PageTitleSlot.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import BackButton from '@/components/common/BackButton.vue'
import Button from '@/components/common/Button.vue'
import ConfirmModal from '@/components/common/ConfirmModal.vue'
import FormTextarea from '@/components/common/FormTextarea.vue'
import Icon from '@/components/common/Icon.vue'
import LinkButton from '@/components/common/LinkButton.vue'
import MenuList, { type MenuItem } from '@/components/common/MenuList.vue'
import ResponsiveMenu from '@/components/common/ResponsiveMenu.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import type { MapPin } from '@/components/location/types'
import InsideEditor, { type InsideTab } from '@/components/places/InsideEditor.vue'
import MovePinModal from '@/components/places/MovePinModal.vue'
import PlacePath, { type PathPart } from '@/components/places/PlacePath.vue'
import PlaceTimeline from '@/components/places/PlaceTimeline.vue'
import PlaceTree from '@/components/places/PlaceTree.vue'
import PlacesOff from '@/components/places/PlacesOff.vue'
import SiteFormModal from '@/components/places/SiteFormModal.vue'
import { approximateWords, mapsHref } from '@/components/places/placeBrief'
import {
  childrenByParent,
  countsText,
  insideRows,
  locationPath,
  parseKey,
  pinOf,
  withinLocation,
  type Translate,
} from '@/components/places/placesModel'
import { TEXT_ACTION } from '@/components/places/styles'
import { formatDay } from '@/components/assets/assetTimeline'
import { useMobileDetection } from '@/composables/useMobileDetection'
import { usePageTitle } from '@/composables/usePageTitle'
import { usePlaces } from '@/composables/usePlaces'
import { usePlacesMap } from '@/composables/usePlacesMap'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { openExternalUrl } from '@/platform'
import { useAuthStore } from '@/stores/auth'
import { useClients } from '@/composables/useClients'
import { assetStatusLabel } from '@/utils/assetStatusMeta'
import { extractErrorMessage, isNotFoundError } from '@/utils/errors'

const props = defineProps<{ id: string; locationId?: string }>()

const router = useRouter()
const { $t } = useFluent()
const t = $t as Translate
const auth = useAuthStore()
const queryCache = useWorkspaceQueryCache()
const { isOff } = useWorkspaceFeatures()
const off = computed(() => isOff('places'))
const { mapOn, tileSource } = usePlacesMap()
// The rail folds into the column below `lg`, where two columns stop fitting.
const { isMobile: narrow } = useMobileDetection('lg')
const { sites, locations, assets, counts, openTickets, ticketPlaces } = usePlaces(() => !off.value)

const canEdit = computed(() => auth.isTechnician)
const { nameOf: clientNameOf } = useClients()

const siteId = computed(() => Number(props.id))
const locId = computed(() => (props.locationId ? Number(props.locationId) : null))

// ---- The place --------------------------------------------------------------

const briefQuery = useWorkspaceQuery({
  key: () => (locId.value != null ? placesKeys.locationBrief(locId.value) : placesKeys.siteBrief(siteId.value)),
  query: (): Promise<PlaceBrief> =>
    locId.value != null ? placesService.locationBrief(locId.value) : placesService.siteBrief(siteId.value),
  enabled: () => !off.value,
})
const brief = computed(() => briefQuery.data.value ?? null)
const missing = computed(() => briefQuery.error.value != null && isNotFoundError(briefQuery.error.value))

/** The whole site, for the form: the brief carries no single address parts
 *  for a location, and the form edits the site either way. */
const siteQuery = useWorkspaceQuery({
  key: () => placesKeys.site(siteId.value),
  query: () => placesService.getSite(siteId.value),
  enabled: () => canEdit.value && !off.value,
})

const siteRow = computed(() => sites.value.find((s) => s.id === siteId.value) ?? null)
const siteLocations = computed(() => locations.value.filter((l) => l.site_id === siteId.value && !l.archived_at))
const location = computed(() => siteLocations.value.find((l) => l.id === locId.value) ?? null)
const chain = computed(() => locationPath(locId.value, siteLocations.value))

const siteName = computed(() => brief.value?.identity.site?.name ?? siteRow.value?.name ?? '')
const name = computed(() =>
  locId.value != null ? (brief.value?.identity.location?.name ?? location.value?.name ?? '') : siteName.value,
)
usePageTitle({ title: () => name.value || null })

/** Whose site it is: the brief's, else the pool's. The first crumb, so
 *  two clients' "Head office" are never told apart by town alone. */
const client = computed(() => {
  const fromBrief = brief.value?.identity.client
  if (fromBrief) return fromBrief
  const id = siteRow.value?.client_id
  const name = clientNameOf(id)
  return id != null && name ? { id, name } : null
})

const path = computed<PathPart[]>(() => [
  ...(client.value ? [{ name: client.value.name, to: `/clients/${client.value.id}` }] : []),
  { name: siteName.value, to: `/places/${siteId.value}` },
  ...chain.value.map((l) => ({ name: l.name, to: `/places/${siteId.value}/${l.id}` })),
])

const archived = computed(() => brief.value?.gaps.includes('archived') ?? !!siteRow.value?.archived_at)
const address = computed(() => brief.value?.where.address ?? siteRow.value?.address ?? null)
const noAddress = computed(() => (brief.value ? brief.value.gaps.includes('no_address') : false))
const approximate = computed(() => approximateWords(brief.value?.where, t, siteRow.value?.place_confirmed))
const maps = computed(() => mapsHref(brief.value))
function openMaps(): void {
  if (maps.value) void openExternalUrl(maps.value)
}

// ---- Where: the map ---------------------------------------------------------

const pin = computed<MapPin | null>(() => {
  const where = brief.value?.where
  if (!where || where.latitude == null || where.longitude == null) return null
  const exact = where.precision === 'exact'
  return {
    id: 'place',
    label: name.value,
    lat: where.latitude,
    lon: where.longitude,
    precision: exact ? 'house' : where.precision === 'street' ? 'street' : where.precision === 'town' ? 'locality' : null,
    source: where.pin_by_hand ? 'manual' : null,
    placeConfirmed: exact ? true : (siteRow.value?.place_confirmed ?? null),
    address: where.address,
    locality: where.city,
  }
})
/** The site's map also marks the locations inside that have a pin of their
 *  own (a campus's buildings), each by name. Narrowed to a location, the
 *  map is that location's alone. */
const mapPins = computed<MapPin[]>(() => {
  if (!pin.value) return []
  if (locId.value != null) return [pin.value]
  const inside = siteLocations.value.flatMap((l) => {
    // A location's own pin is always set by hand.
    const own = pinOf(`loc:${l.id}`, l.name, { ...l, precision: 'manual' })
    return own ? [own] : []
  })
  return [pin.value, ...inside]
})
/** Pins a few metres apart would fit at the closest zoom there is, far past
 *  the tile data, where street names are drawn huge. With locations marked,
 *  the map goes no closer than the data does. */
const mapMaxZoom = computed(() => (mapPins.value.length > 1 ? MAX_DATA_ZOOM : undefined))
/** With locations marked too, the accent says which pin is the place itself. */
const mapSelected = computed(() => (mapPins.value.length > 1 ? 'place' : null))
/** The location's own pin, when it has one; otherwise the map shows its site's. */
const ownPin = computed(() => location.value?.latitude != null)

const pinOpen = ref(false)
const pinSaving = ref(false)
const pinError = ref<string | null>(null)
const pinStart = computed<LatLon | null>(() => {
  if (pin.value) return { lat: pin.value.lat, lon: pin.value.lon }
  const other = sites.value.find((s) => s.latitude != null && s.longitude != null)
  return other ? { lat: other.latitude!, lon: other.longitude! } : null
})

async function refreshPlace(): Promise<void> {
  await queryCache.invalidateQueries({ key: ['places'] })
}

async function savePin(point: LatLon | null): Promise<void> {
  pinSaving.value = true
  pinError.value = null
  try {
    if (locId.value != null) {
      await placesService.setLocationPin(locId.value, point ? { latitude: point.lat, longitude: point.lon } : null)
    } else if (point) await placesService.setSitePin(siteId.value, point.lat, point.lon)
    await refreshPlace()
    pinOpen.value = false
  } catch (e) {
    pinError.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    pinSaving.value = false
  }
}

// ---- How to get in: the notes -----------------------------------------------

const notes = computed(() => brief.value?.getting_in.notes ?? [])
/** The note of the place this page is about; the levels above it read only. */
const ownNote = computed(() =>
  notes.value.find((n) => (locId.value != null ? n.place === 'location' && n.id === locId.value : n.place === 'site')),
)
const inheritedNotes = computed(() => notes.value.filter((n) => n !== ownNote.value))
const editingNotes = ref(false)
const notesDraft = ref('')
const notesSaving = ref(false)
const notesError = ref<string | null>(null)

function editNotes(): void {
  notesDraft.value = ownNote.value?.text ?? ''
  notesError.value = null
  editingNotes.value = true
}

async function saveNotes(): Promise<void> {
  notesSaving.value = true
  notesError.value = null
  const text = notesDraft.value.trim() || null
  try {
    if (locId.value != null) await placesService.updateLocation(locId.value, { notes: text })
    else await placesService.updateSite(siteId.value, { notes: text })
    await refreshPlace()
    editingNotes.value = false
  } catch (e) {
    notesError.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    notesSaving.value = false
  }
}
watch([siteId, locId], () => {
  editingNotes.value = false
  assetChip.value = null
})

// ---- What is here now -------------------------------------------------------

/** The locations this page covers: the narrowed one and all inside it, or
 *  null for the whole site. */
const scope = computed(() => (locId.value != null ? withinLocation(locId.value, siteLocations.value) : null))
function inScope(row: { site_id?: number | null; location_id?: number | null }): boolean {
  if (row.site_id !== siteId.value) return false
  return scope.value === null || (row.location_id != null && scope.value.has(row.location_id))
}
const locationById = computed(() => new Map(siteLocations.value.map((l) => [l.id, l])))
/** A location's name as read from this page: its path below the page's own place. */
function whereName(locationId: number | null | undefined): string {
  if (locationId == null) return ''
  const full = locationPath(locationId, siteLocations.value)
  const from = locId.value != null ? full.findIndex((l) => l.id === locId.value) + 1 : 0
  return full.slice(from).map((l) => l.name).join(' › ')
}

const hereTickets = computed(() => {
  const rows = ticketPlaces.value
    .filter((p) => inScope(p) && openTickets.value.has(p.ticket_id))
    .map((p) => {
      const ticket = openTickets.value.get(p.ticket_id)!
      const assignee = ticket.assignee_uuid ? pool.get<{ name?: string }>('user', ticket.assignee_uuid)?.name : null
      return { id: ticket.id, number: ticket.number, title: ticket.title, where: whereName(p.location_id), who: assignee ?? '' }
    })
    .sort((a, b) => b.number - a.number)
  if (rows.length > 0 || !brief.value) return rows
  // The pool isn't here yet: the brief's five newest stand in.
  return brief.value.here_now.open_tickets
    .filter((ticket) => ticket.number != null)
    .map((ticket) => ({
      id: ticket.id,
      number: ticket.number!,
      title: ticket.title ?? '',
      where: whereName(ticket.location_id),
      who: ticket.assignee?.name ?? '',
    }))
})

const hereAssets = computed(() => assets.value.filter(inScope))
/** The chips: the levels directly under the page's place that hold assets. */
const assetChip = ref<number | null>(null)
const assetChips = computed(() => {
  const children = childrenByParent(siteLocations.value).get(locId.value ?? null) ?? []
  return children.filter((l) => (counts.value.locations.get(l.id)?.assets ?? 0) > 0)
})
const ASSET_ROWS_MAX = 100
const showAllAssets = ref(false)
const assetGroups = computed(() => {
  const within = assetChip.value != null ? withinLocation(assetChip.value, siteLocations.value) : null
  const groups = new Map<number | null, typeof hereAssets.value>()
  let shown = 0
  const sorted = hereAssets.value
    .filter((a) => within === null || (a.location_id != null && within.has(a.location_id)))
    .sort((a, b) => a.name.localeCompare(b.name))
  for (const asset of sorted) {
    if (!showAllAssets.value && shown >= ASSET_ROWS_MAX) break
    const key = asset.location_id != null && locationById.value.has(asset.location_id) ? asset.location_id : null
    const list = groups.get(key) ?? []
    list.push(asset)
    groups.set(key, list)
    shown += 1
  }
  // Outline order, with what sits at the place itself (in no location) last.
  const order = insideRows(siteLocations.value, counts.value).map((r) => parseKey(r.id)!.id)
  const keys = [...groups.keys()].sort((a, b) => {
    if (a === null) return 1
    if (b === null) return -1
    return order.indexOf(a) - order.indexOf(b)
  })
  return {
    total: sorted.length,
    groups: keys.map((key) => ({
      key,
      heading: key === null ? (keys.length > 1 ? t('places-assets-no-location') : '') : whereName(key) || name.value,
      assets: groups.get(key)!,
    })),
  }
})

const standins = computed(() => brief.value?.here_now.standins ?? [])

const hereCounts = computed(() => {
  const fromBrief = brief.value?.here_now.counts
  const mine = locId.value != null ? counts.value.locations.get(locId.value) : counts.value.sites.get(siteId.value)
  const assetsCount = fromBrief?.assets ?? mine?.assets ?? 0
  const tickets = fromBrief?.open_tickets ?? mine?.tickets ?? 0
  const parts: { key: string; text: string; anchor: string }[] = []
  if (assetsCount) parts.push({ key: 'assets', text: t('places-count-assets', { count: assetsCount }), anchor: 'place-assets' })
  if (tickets) parts.push({ key: 'tickets', text: t('places-count-open-tickets', { count: tickets }), anchor: 'place-tickets' })
  if (fromBrief?.standins) parts.push({ key: 'standins', text: t('places-count-standins', { count: fromBrief.standins }), anchor: 'place-standins' })
  return parts
})

function scrollTo(anchor: string): void {
  document.getElementById(anchor)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

// ---- Inside, and the facts --------------------------------------------------

const inside = computed(() => insideRows(siteLocations.value, counts.value, locId.value))
/** On a phone, Inside lists one level and each row pushes the page, narrowed. */
const insideOneLevel = computed(() =>
  (childrenByParent(siteLocations.value).get(locId.value ?? null) ?? []).map((l) => ({
    id: `loc:${l.id}` as const,
    level: 0,
    name: l.name,
    aside: countsText(counts.value.locations.get(l.id), t) || undefined,
  })),
)
function openLocation(key: string): void {
  const p = parseKey(key)
  if (p?.kind === 'loc') void router.push(`/places/${siteId.value}/${p.id}`)
}

const insideOpen = ref(false)
const insideTab = ref<InsideTab>('type')
function openInside(tab: InsideTab): void {
  insideTab.value = tab
  insideOpen.value = true
}

const contactsQuery = useWorkspaceQuery({
  key: () => placesKeys.contacts(siteId.value),
  query: () => placesService.listContacts(siteId.value),
  enabled: () => !off.value,
})
const facts = computed(() => {
  const out: { key: string; label: string; value: string; to?: string }[] = []
  if (client.value) out.push({ key: 'client', label: t('places-fact-client'), value: client.value.name, to: `/clients/${client.value.id}` })
  const zone = brief.value?.where.time_zone ?? siteRow.value?.time_zone
  if (zone) out.push({ key: 'zone', label: t('places-fact-time-zone'), value: zone.split('/').pop()!.replace(/_/g, ' ') })
  const contacts = (contactsQuery.data.value ?? [])
    .map((c) => pool.get<{ name?: string }>('user', c.user_uuid)?.name)
    .filter((n): n is string => !!n)
  if (contacts.length) out.push({ key: 'contact', label: t('places-fact-contact'), value: contacts.join(', ') })
  return out
})

// ---- Editing the place ------------------------------------------------------

const formOpen = ref(false)
const confirmArchive = ref(false)
const confirmDelete = ref(false)
const actionError = ref<string | null>(null)
const acting = ref(false)

const menuOpen = ref(false)
const menuTrigger = ref<HTMLElement | null>(null)
const menuAnchor = computed(() => ({ type: 'element' as const, element: () => menuTrigger.value }))
const menuItems = computed<MenuItem[]>(() => {
  const items: MenuItem[] = [{ id: 'edit', label: t('places-menu-edit-site'), icon: 'rename' }]
  if (mapOn.value && !noAddress.value) {
    items.push({ id: 'pin', label: pin.value && (locId.value == null || ownPin.value) ? t('places-move-pin') : t('places-set-pin'), icon: 'mapPin' })
  }
  items.push({ id: 'arrange', label: t('places-menu-arrange'), icon: 'list' })
  if (locId.value != null) items.push({ id: 'delete', label: t('places-menu-delete-location'), icon: 'trash', danger: true })
  else if (archived.value) items.push({ id: 'restore', label: t('places-menu-restore'), icon: 'restore' })
  else items.push({ id: 'archive', label: t('places-menu-archive'), icon: 'archive' })
  return items
})

function onMenu(id: string): void {
  menuOpen.value = false
  if (id === 'edit') formOpen.value = true
  else if (id === 'pin') pinOpen.value = true
  else if (id === 'arrange') openInside('arrange')
  else if (id === 'archive') confirmArchive.value = true
  else if (id === 'delete') confirmDelete.value = true
  else if (id === 'restore') void act(() => placesService.restoreSite(siteId.value))
}

async function act(work: () => Promise<unknown>, then?: () => void): Promise<void> {
  acting.value = true
  actionError.value = null
  try {
    await work()
    await refreshPlace()
    then?.()
  } catch (e) {
    actionError.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    acting.value = false
    confirmArchive.value = false
    confirmDelete.value = false
  }
}

function onSiteSaved(site: Site): void {
  formOpen.value = false
  queryCache.setQueryData(placesKeys.site(site.id), site)
}

const deleteInside = computed(() => (locId.value != null ? withinLocation(locId.value, siteLocations.value).size - 1 : 0))
function deleteLocation(): Promise<void> {
  const parent = location.value?.parent_id
  return act(
    () => placesService.deleteLocation(locId.value!),
    () => void router.replace(parent != null ? `/places/${siteId.value}/${parent}` : `/places/${siteId.value}`),
  )
}
</script>

<template>
  <PlacesOff v-if="off" />

  <div v-else-if="missing" class="flex flex-col items-start gap-3 p-6 sm:p-10" data-testid="place-missing">
    <h1 class="text-lg font-semibold text-primary">{{ $t('places-missing-title') }}</h1>
    <p class="text-sm text-secondary">{{ $t('places-missing-body') }}</p>
    <LinkButton to="/places" variant="secondary" size="sm">{{ $t('places-title') }}</LinkButton>
  </div>

  <div v-else class="flex flex-col" data-testid="place-view">
    <!-- The name, first on the page on a phone; from `sm` up it is in the header. -->
    <PageTitleSlot class="mx-2.5 mt-3" />

    <!-- Top bar: back, the place's path, and the actions. -->
    <div class="mx-auto flex w-full max-w-8xl items-center gap-3 px-4 pt-4 max-sm:pt-1 sm:px-6">
      <BackButton fallback-route="/places" :label="$t('places-title')" compact />
      <p class="min-w-0 flex-1 truncate text-sm">
        <PlacePath v-if="path.length > 1" :parts="path" :collapse="narrow" />
      </p>
      <LinkButton v-if="maps && !narrow" :href="maps" size="sm" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</LinkButton>
      <button
        v-if="canEdit"
        ref="menuTrigger"
        type="button"
        class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-md p-1.5 text-secondary transition-colors hover:bg-surface-hover hover:text-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-accent sm:min-h-0 sm:min-w-0"
        :class="{ 'bg-surface-hover text-primary': menuOpen }"
        :aria-label="$t('places-menu')"
        :title="$t('places-menu')"
        data-testid="place-menu"
        @click="menuOpen = !menuOpen"
      >
        <Icon name="more" size="md" />
      </button>
      <ResponsiveMenu
        :open="menuOpen"
        :anchor="menuAnchor"
        :title="$t('places-menu')"
        placement="bottom-end"
        role="menu"
        :auto-focus="false"
        popover-class="bg-surface border border-default rounded-lg shadow-lg py-1 min-w-[200px]"
        @close="menuOpen = false"
      >
        <MenuList :items="menuItems" @select="onMenu" />
      </ResponsiveMenu>
    </div>

    <div class="mx-auto flex w-full max-w-8xl flex-col gap-6 px-4 py-4 sm:px-6 lg:flex-row lg:items-start">
      <!-- The reading column. -->
      <div class="flex min-w-0 flex-1 flex-col gap-6">
        <AlertMessage v-if="actionError" type="error" :message="actionError" />

        <!-- 1. Where it is. -->
        <section class="flex flex-col gap-3" :aria-label="$t('places-section-where')">
          <div v-if="narrow && mapOn && pin" class="aspect-video overflow-hidden rounded-xl border border-default" data-testid="place-map">
            <LocationMap :pins="mapPins" :selected="mapSelected" :max-zoom="mapMaxZoom" :interactive="false" :tile-source="tileSource" :fallback-foot="false" :approximate-chip="false" :label="$t('places-map-of', { name })" />
          </div>
          <div class="flex flex-col gap-0.5">
            <p v-if="address" class="text-base text-primary [overflow-wrap:anywhere]" data-testid="place-address">{{ address }}</p>
            <p v-else-if="noAddress" class="text-base text-secondary">{{ $t('places-no-fixed-address') }}</p>
            <p v-if="approximate" class="text-sm text-secondary" data-testid="place-approximate">{{ approximate }}</p>
            <p v-if="archived" class="text-sm text-secondary">{{ $t('places-archived-note') }}</p>
          </div>
          <div v-if="narrow && (maps || (canEdit && mapOn && !noAddress))" class="flex flex-wrap items-center gap-x-5 gap-y-2 text-base">
            <LinkButton v-if="maps" :href="maps" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</LinkButton>
            <button v-if="canEdit && mapOn && !noAddress" type="button" :class="TEXT_ACTION" @click="pinOpen = true">
              {{ pin ? $t('places-move-pin') : $t('places-set-pin') }}
            </button>
          </div>
        </section>

        <!-- 2. How to get in. Staff only; never sent to a requester. -->
        <section
          v-if="notes.length || canEdit"
          class="flex flex-col gap-2"
          :aria-label="$t('places-section-getting-in')"
          data-testid="place-notes"
        >
          <div v-for="note in inheritedNotes" :key="`${note.place}:${note.id}`" class="flex flex-col gap-0.5">
            <h3 class="text-xs font-medium text-secondary">{{ note.name }}</h3>
            <p class="max-w-prose whitespace-pre-line text-sm text-primary [overflow-wrap:anywhere] max-sm:text-base">{{ note.text }}</p>
          </div>
          <form v-if="editingNotes" class="flex max-w-prose flex-col gap-2" @submit.prevent="saveNotes">
            <AlertMessage v-if="notesError" type="error" :message="notesError" />
            <FormTextarea v-model="notesDraft" :aria-label="$t('places-notes-label')" :description="$t('places-notes-hint')" :rows="3" :max-rows="10" autofocus />
            <div class="flex items-center gap-2">
              <Button type="submit" size="sm" :loading="notesSaving">{{ $t('common-save') }}</Button>
              <Button size="sm" variant="ghost" @click="editingNotes = false">{{ $t('common-cancel') }}</Button>
            </div>
          </form>
          <div v-else-if="ownNote" class="flex flex-col gap-0.5">
            <h3 v-if="inheritedNotes.length" class="text-xs font-medium text-secondary">{{ ownNote.name }}</h3>
            <div class="flex items-start justify-between gap-4">
              <p class="max-w-prose whitespace-pre-line text-sm text-primary [overflow-wrap:anywhere] max-sm:text-base">{{ ownNote.text }}</p>
              <button v-if="canEdit" type="button" class="shrink-0 text-sm" :class="TEXT_ACTION" data-testid="place-notes-edit" @click="editNotes">{{ $t('common-edit') }}</button>
            </div>
          </div>
          <button v-else-if="canEdit && brief" type="button" class="self-start text-sm max-sm:text-base" :class="TEXT_ACTION" data-testid="place-notes-add" @click="editNotes">
            {{ $t('places-notes-add') }}
          </button>
        </section>

        <!-- 3. What is here now. -->
        <section v-if="hereCounts.length" class="flex flex-col gap-0.5" aria-labelledby="place-here-title">
          <h2 id="place-here-title" class="text-xs font-medium text-secondary max-sm:text-sm">{{ $t('places-here-now') }}</h2>
          <p class="text-sm text-primary max-sm:text-base">
            <template v-for="(part, i) in hereCounts" :key="part.key">
              <span v-if="i > 0" class="text-tertiary" aria-hidden="true"> · </span>
              <a :href="`#${part.anchor}`" class="hover:underline" @click.prevent="scrollTo(part.anchor)">{{ part.text }}</a>
            </template>
          </p>
        </section>

        <!-- Inside, on a phone: one level, each row pushes the page, narrowed. -->
        <section v-if="narrow && (insideOneLevel.length || canEdit)" class="flex flex-col gap-1" aria-labelledby="place-inside-title-narrow">
          <div class="flex items-center justify-between gap-3">
            <h2 id="place-inside-title-narrow" class="text-sm font-semibold text-primary">{{ $t('places-inside') }}</h2>
            <button v-if="canEdit" type="button" class="text-sm" :class="TEXT_ACTION" @click="openInside('type')">{{ $t('places-inside-add-short') }}</button>
          </div>
          <PlaceTree v-if="insideOneLevel.length" :rows="insideOneLevel" touch pushes :label="$t('places-inside')" class="-mx-2 divide-y divide-default" @select="openLocation" />
        </section>

        <section v-if="standins.length" id="place-standins" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="place-standins-title">
          <h2 id="place-standins-title" class="text-sm font-semibold text-primary">{{ $t('places-standins') }}</h2>
          <ul class="flex flex-col divide-y divide-default rounded-lg border border-default bg-surface">
            <li v-for="s in standins" :key="s.id" class="flex flex-col gap-x-3 px-3 py-2 text-sm sm:flex-row sm:flex-wrap sm:items-baseline">
              <RouterLink v-if="s.standin_asset_id != null" :to="`/assets/${s.standin_asset_id}`" class="font-medium text-primary hover:underline max-sm:text-base">{{ s.label }}</RouterLink>
              <span v-else class="font-medium text-primary max-sm:text-base">{{ s.label }}</span>
              <span class="text-secondary">{{ [s.original ? $t('places-standin-for', { original: s.original }) : null, whereName(s.location_id), $t('places-standin-since', { date: formatDay(s.since.slice(0, 10), 'monthDay') })].filter(Boolean).join(' · ') }}</span>
            </li>
          </ul>
        </section>

        <section v-if="hereTickets.length" id="place-tickets" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="place-tickets-title">
          <h2 id="place-tickets-title" class="text-sm font-semibold text-primary">{{ $t('places-open-tickets') }}</h2>
          <ul class="flex flex-col divide-y divide-default rounded-lg border border-default bg-surface" data-testid="place-tickets">
            <li v-for="ticket in hereTickets" :key="ticket.id" class="flex flex-col gap-x-3 px-3 py-2 text-sm sm:flex-row sm:items-baseline">
              <span class="hidden w-12 shrink-0 tabular-nums text-secondary sm:block">#{{ ticket.number }}</span>
              <RouterLink :to="ticketRoute(ticket.number)" class="min-w-0 flex-1 font-medium text-primary hover:underline max-sm:text-base sm:truncate">{{ ticket.title }}</RouterLink>
              <span class="shrink-0 text-secondary sm:hidden">{{ [`#${ticket.number}`, ticket.where, ticket.who].filter(Boolean).join(' · ') }}</span>
              <span class="hidden w-40 shrink-0 truncate text-secondary sm:block">{{ ticket.where }}</span>
              <span class="hidden w-32 shrink-0 truncate text-secondary sm:block">{{ ticket.who }}</span>
            </li>
          </ul>
        </section>

        <section id="place-assets" class="flex scroll-mt-4 flex-col gap-2" aria-labelledby="place-assets-title">
          <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
            <h2 id="place-assets-title" class="text-sm font-semibold text-primary">{{ $t('places-assets') }}</h2>
            <div v-if="assetChips.length > 1" class="-mx-4 flex gap-1 overflow-x-auto px-4 sm:mx-0 sm:px-0" role="group" :aria-label="$t('places-assets-by-location')">
              <button
                v-for="chip in [null, ...assetChips]"
                :key="chip?.id ?? 'all'"
                type="button"
                class="shrink-0 rounded-full px-2.5 py-1 text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent pointer-coarse:px-3 pointer-coarse:py-1.5 pointer-coarse:text-sm"
                :class="assetChip === (chip?.id ?? null) ? 'bg-surface-hover font-medium text-primary' : 'text-secondary hover:bg-surface-alt hover:text-primary'"
                :aria-pressed="assetChip === (chip?.id ?? null)"
                @click="assetChip = chip?.id ?? null"
              >{{ chip?.name ?? $t('places-assets-all') }}</button>
            </div>
          </div>
          <div v-if="assetGroups.total > 0" class="flex flex-col rounded-lg border border-default bg-surface" data-testid="place-assets">
            <div v-for="group in assetGroups.groups" :key="group.key ?? 'site'" class="flex flex-col border-b border-default last:border-b-0">
              <h3 v-if="group.heading" class="px-3 pt-2 text-xs font-medium text-secondary">{{ group.heading }}</h3>
              <ul class="flex flex-col py-1">
                <li v-for="asset in group.assets" :key="asset.id" class="flex flex-col gap-x-3 px-3 py-1 text-sm sm:flex-row sm:items-baseline">
                  <RouterLink :to="`/assets/${asset.id}`" class="text-primary hover:underline max-sm:text-base sm:w-56 sm:shrink-0 sm:truncate">{{ asset.name }}</RouterLink>
                  <span class="text-secondary sm:hidden">{{ [asset.asset_tag, assetStatusLabel($t, asset.status)].filter(Boolean).join(' · ') }}</span>
                  <span class="hidden w-28 shrink-0 truncate tabular-nums text-secondary sm:block">{{ asset.asset_tag }}</span>
                  <span class="hidden min-w-0 flex-1 text-secondary sm:block">{{ assetStatusLabel($t, asset.status) }}</span>
                </li>
              </ul>
            </div>
            <div v-if="!showAllAssets && assetGroups.total > ASSET_ROWS_MAX" class="border-t border-default px-3 py-2 text-sm">
              <button type="button" :class="TEXT_ACTION" @click="showAllAssets = true">{{ $t('places-assets-show-all', { count: assetGroups.total }) }}</button>
            </div>
          </div>
          <p v-else class="text-sm text-secondary" data-testid="place-assets-empty">{{ $t('places-assets-empty') }}</p>
        </section>

        <!-- 4. What happened here. -->
        <PlaceTimeline :site-id="siteId" :location-id="locId" :site-name="siteName" />
      </div>

      <!-- The rail: the map, the facts, and what is inside. -->
      <aside v-if="!narrow" class="flex w-[340px] shrink-0 flex-col gap-5" data-testid="place-rail">
        <div v-if="mapOn && (pin || (canEdit && !noAddress))" class="flex flex-col gap-2">
          <div v-if="pin" class="aspect-[4/3] overflow-hidden rounded-xl border border-default" data-testid="place-map">
            <LocationMap :pins="mapPins" :selected="mapSelected" :max-zoom="mapMaxZoom" :tile-source="tileSource" :fallback-foot="false" :approximate-chip="false" :label="$t('places-map-of', { name })" />
          </div>
          <button v-if="canEdit && !noAddress" type="button" class="self-start text-sm" :class="TEXT_ACTION" data-testid="place-move-pin" @click="pinOpen = true">
            {{ pin ? $t('places-move-pin') : $t('places-set-pin') }}
          </button>
        </div>

        <dl v-if="facts.length" class="flex flex-col gap-1.5 text-sm">
          <div v-for="fact in facts" :key="fact.key" class="flex gap-3">
            <dt class="w-24 shrink-0 text-secondary">{{ fact.label }}</dt>
            <dd class="min-w-0 text-primary [overflow-wrap:anywhere]">
              <RouterLink v-if="fact.to" :to="fact.to" class="hover:underline" :data-testid="`place-fact-${fact.key}`">{{ fact.value }}</RouterLink>
              <template v-else>{{ fact.value }}</template>
            </dd>
          </div>
        </dl>

        <section v-if="inside.length || canEdit" class="flex flex-col gap-1" aria-labelledby="place-inside-title">
          <div class="flex items-center justify-between gap-3">
            <h2 id="place-inside-title" class="text-sm font-semibold text-primary">{{ $t('places-inside') }}</h2>
            <button v-if="canEdit" type="button" class="text-sm" :class="TEXT_ACTION" data-testid="place-inside-add" @click="openInside('type')">{{ $t('places-inside-add-short') }}</button>
          </div>
          <PlaceTree v-if="inside.length" :rows="inside" :label="$t('places-inside')" class="-mx-1" @select="openLocation" />
          <p v-else class="text-sm text-secondary">{{ $t('places-inside-empty') }}</p>
        </section>
      </aside>
    </div>

    <SiteFormModal :show="formOpen" :site="siteQuery.data.value ?? null" @close="formOpen = false" @saved="onSiteSaved" />
    <InsideEditor
      :show="insideOpen"
      :site-id="siteId"
      :site-name="siteName"
      :parent-id="locId"
      :parent-name="location?.name ?? null"
      :start-tab="insideTab"
      @close="insideOpen = false"
    />
    <MovePinModal
      v-if="mapOn && tileSource"
      :show="pinOpen"
      :name="name"
      :tile-source="tileSource"
      :start="pinStart"
      :zoom="pin ? 16 : pinStart ? 10 : 3"
      :removable="ownPin"
      :saving="pinSaving"
      :error="pinError"
      @close="pinOpen = false"
      @save="savePin"
      @remove="savePin(null)"
    />
    <ConfirmModal
      :show="confirmArchive"
      :title="$t('places-archive-title', { name: siteName })"
      :message="$t('places-archive-body')"
      :confirm-label="$t('places-menu-archive')"
      :loading="acting"
      @confirm="act(() => placesService.archiveSite(siteId))"
      @close="confirmArchive = false"
    />
    <ConfirmModal
      :show="confirmDelete"
      :title="$t('places-inside-delete-title', { name })"
      :message="deleteInside > 0 ? $t('places-inside-delete-body-inside', { count: deleteInside }) : $t('places-inside-delete-body')"
      :confirm-label="$t('common-delete')"
      variant="danger"
      :loading="acting"
      @confirm="deleteLocation"
      @close="confirmDelete = false"
    />
  </div>
</template>
