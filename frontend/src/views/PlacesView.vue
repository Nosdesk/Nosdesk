<!--
Places: the workspace's sites and open jobs, as a tree beside a live map.

The tree and the map are one browser. A row and its pin select and point at
each other, the accent on the map means selected and nothing else, and the
tree is never filtered by what the map happens to show. Choosing a place
keeps the map and swaps the list for that place's summary; the choice lives
in the address, so Back steps from the summary to the list and then out.

Four layouts, one set of parts:
- desktop with the map: a 360 px pane that stacks list and summary, and the
  map in the rest;
- desktop with no map: the list beside the chosen place's summary, since
  the pane the map would fill is where "where is it" gets answered;
- a phone with the map: the map with a sheet at three heights;
- a phone with no map: the list, then the summary.

The map pane is drawn only while the effective map is on (the server
offers it and the workspace's `maps` engine is on). Off, no `<LocationMap>`
mounts and no tile is asked for.

Once the workspace has a client, each client is a level of the tree above
its sites, with the workspace's own under "Our places"; choosing a client
shows its summary and fits the map to its sites. Before then nothing here
mentions clients but one quiet link at the foot, the way in to make the
first.

While assets at no site carry a typed location (the 1.1 free text), the
list offers to sort them into places (`TypedLocationsModal`), read from the
pool like the rest of the page. On a phone, an empty page with strings to
sort opens its sheet at half, so the way in is in view.
-->
<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { placesService } from '@nosdesk/core/services/placesService'
import type { Site } from '@nosdesk/core/types/places'
import { zoomForPrecision, type LatLon } from '@nosdesk/core/utils/mapTiles'
import Icon from '@/components/common/Icon.vue'
import IconButton from '@/components/common/IconButton.vue'
import ClientSummary from '@/components/places/ClientSummary.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import type { MapBounds, MapView } from '@/components/location/mapEngine'
import MovePinModal from '@/components/places/MovePinModal.vue'
import PlaceSummary from '@/components/places/PlaceSummary.vue'
import PlacesList, { type PlacesSegment } from '@/components/places/PlacesList.vue'
import PlacesOff from '@/components/places/PlacesOff.vue'
import PlacesSheet, { type SheetDetent } from '@/components/places/PlacesSheet.vue'
import SiteFormModal from '@/components/places/SiteFormModal.vue'
import TypedLocationsModal from '@/components/places/TypedLocationsModal.vue'
import { typedCounts, typedLocations } from '@/components/places/typedLocations'
import {
  clientKey,
  countsText,
  groupCountsText,
  groupJobs,
  homesToName,
  insideRows,
  jobKey,
  jobRow,
  locationKey,
  OWN_KEY,
  parseKey,
  siteKey,
  sitePins,
  siteTown,
  siteTreeRows,
  type PlaceTreeRow,
  type Translate,
} from '@/components/places/placesModel'
import { useClients } from '@/composables/useClients'
import { useMobileDetection } from '@/composables/useMobileDetection'
import { usePageCreateAction } from '@/composables/usePageCreateAction'
import { usePlaces } from '@/composables/usePlaces'
import { usePlacesMap } from '@/composables/usePlacesMap'
import { useToday } from '@/composables/useToday'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useAuthStore } from '@/stores/auth'
import { extractErrorMessage } from '@/utils/errors'

const route = useRoute()
const router = useRouter()
const { $t } = useFluent()
const t = $t as Translate
const auth = useAuthStore()
const queryCache = useWorkspaceQueryCache()
const today = useToday()
const { isOff } = useWorkspaceFeatures()
const off = computed(() => isOff('places'))
const { mapOn, tileSource } = usePlacesMap()
const { isMobile: phone } = useMobileDetection('md')
const { sites, locations, assets, counts, jobs, jobPins, jobPinIds, archivedCount } = usePlaces(() => !off.value)
const clients = useClients()
/** The clients the tree draws as a level: none until the workspace has one. */
const treeClients = computed(() => (clients.shown.value ? clients.all.value : []))

const canEdit = computed(() => auth.isTechnician)

// ---- Typed locations to sort ------------------------------------------------

const typed = computed(() => (canEdit.value ? typedLocations(assets.value) : []))
const typedSummary = computed(() => (typed.value.length ? typedCounts(typed.value) : null))
const sortOpen = ref(false)

// ---- What is chosen, from the address ---------------------------------------

function idOf(value: unknown): number | null {
  const n = Number(Array.isArray(value) ? value[0] : value)
  return Number.isInteger(n) && n > 0 ? n : null
}

/** The chosen row: a job, a location, a site, or a client. */
const selected = computed<string | null>(() => {
  const job = idOf(route.query.job)
  if (job) return jobKey(job)
  const loc = idOf(route.query.loc)
  if (loc) return locationKey(loc)
  const site = idOf(route.query.site)
  if (site) return siteKey(site)
  const client = idOf(route.query.client)
  return client && treeClients.value.length ? clientKey(client) : null
})

const selectedLocation = computed(() => {
  const p = parseKey(selected.value)
  return p?.kind === 'loc' ? (locations.value.find((l) => l.id === p.id) ?? null) : null
})
const selectedSiteId = computed(() => {
  const p = parseKey(selected.value)
  if (p?.kind === 'site') return p.id
  return selectedLocation.value?.site_id ?? null
})
const selectedSite = computed(() => sites.value.find((s) => s.id === selectedSiteId.value) ?? null)
const selectedJob = computed(() => {
  const p = parseKey(selected.value)
  return p?.kind === 'job' ? (jobs.value.find((j) => j.ticketId === p.id) ?? null) : null
})
const selectedClient = computed(() => {
  const p = parseKey(selected.value)
  return p?.kind === 'client' ? (clients.byId.value.get(p.id) ?? null) : null
})

const segment = computed<PlacesSegment>({
  get: () => (route.query.show === 'jobs' ? 'jobs' : 'sites'),
  set: (value) => {
    void router.replace({ query: value === 'jobs' ? { show: 'jobs' } : {} })
  },
})

/** Whether the summary on screen was reached from the list in this visit,
 *  so leaving it is a step back and not a new entry. */
let pushedFromList = false

function select(key: string | null): void {
  // "Our places" is a group, not a place: choosing it opens or closes it.
  if (key === OWN_KEY) return toggle(key)
  const p = parseKey(key)
  const base: Record<string, string> = segment.value === 'jobs' ? { show: 'jobs' } : {}
  if (!p) {
    if (!selected.value) return
    if (pushedFromList) {
      pushedFromList = false
      router.back()
    } else void router.replace({ query: base })
    return
  }
  const query =
    p.kind === 'job'
      ? { show: 'jobs', job: String(p.id) }
      : p.kind === 'loc'
        ? { ...base, loc: String(p.id) }
        : p.kind === 'client'
          ? { ...base, client: String(p.id) }
          : { ...base, site: String(p.id) }
  // A chosen client opens in the tree, so its sites are there on the way back.
  if (p.kind === 'client' && !expanded.value.has(clientKey(p.id))) {
    expanded.value = new Set([...expanded.value, clientKey(p.id)])
  }
  if (selected.value) void router.replace({ query })
  else {
    pushedFromList = true
    void router.push({ query })
  }
}

// ---- The list ---------------------------------------------------------------

const query = ref('')
const showArchived = ref(false)
const onlyOnMap = ref(false)
const expanded = ref<Set<string>>(new Set())
const highlighted = ref<string | null>(null)
const bounds = ref<MapBounds | null>(null)

function toggle(key: string): void {
  const next = new Set(expanded.value)
  if (next.has(key)) next.delete(key)
  else next.add(key)
  expanded.value = next
}

const hasSites = computed(() => sites.value.some((s) => !s.archived_at) || archivedCount.value > 0)
/** Jobs join the page once one has a place: a workspace that places none
 *  isn't shown its whole queue as suggestions. */
const placedJobs = computed(() => jobs.value.filter((j) => !j.suggested))
const hasJobs = computed(() => placedJobs.value.length > 0)
const shownSegment = computed<PlacesSegment>(() =>
  hasSites.value && hasJobs.value ? segment.value : hasJobs.value ? 'jobs' : 'sites',
)

/** Homes that don't say who lives there; asked of those who can say. */
const homes = computed(() => (canEdit.value ? homesToName(sites.value) : []))
const onlyHomes = ref(false)
// The last one named puts the whole list back.
watch(
  () => homes.value.length,
  (left) => {
    if (!left) onlyHomes.value = false
  },
)

const siteRows = computed(() => {
  const listed = onlyHomes.value ? homes.value : sites.value
  // Listing only the homes opens the groups they are in, and leaves out the rest.
  const holding = new Set(listed.map((s) => s.client_id))
  return siteTreeRows(listed, locations.value, counts.value, t, {
    expanded: onlyHomes.value
      ? new Set([...expanded.value, OWN_KEY, ...treeClients.value.map((c) => clientKey(c.id))])
      : expanded.value,
    query: query.value,
    showArchived: showArchived.value,
    clients: onlyHomes.value ? treeClients.value.filter((c) => holding.has(c.id)) : treeClients.value,
  })
})

const pinById = computed(() => new Map(jobPins.value.map((p) => [p.id, p])))
/** The pin a row is drawn by: a job's is its place's, shared with the other jobs there. */
function pinOfRow(key: string | null): string | null {
  const p = parseKey(key)
  return p?.kind === 'job' ? (jobPinIds.value.get(p.id) ?? null) : key
}
/** The jobs drawn by a pin. */
function jobsAtPin(pinId: string): number[] {
  return jobs.value.filter((job) => jobPinIds.value.get(job.ticketId) === pinId).map((job) => job.ticketId)
}
function inView(point: LatLon): boolean {
  const b = bounds.value
  if (!b) return true
  return point.lat <= b.north && point.lat >= b.south && point.lon >= b.west && point.lon <= b.east
}
const jobGroups = computed(() => {
  const narrowed =
    onlyOnMap.value && mapOn.value
      ? jobs.value.filter((job) => {
          const pin = pinById.value.get(jobPinIds.value.get(job.ticketId) ?? '')
          return pin ? inView(pin) : false
        })
      : jobs.value
  return groupJobs(narrowed, today.value, query.value).map((group) => ({
    day: group.day,
    rows: group.jobs.map((job) => jobRow(job, t)),
  }))
})

/** The line under Find at the sheet's peek. */
const countLine = computed(() => {
  const parts: string[] = []
  const live = sites.value.filter((s) => !s.archived_at).length
  if (live) parts.push(t('places-count-sites', { count: live }))
  const dueToday = placedJobs.value.filter((j) => j.day === today.value).length
  if (dueToday) parts.push(t('places-count-jobs-today', { count: dueToday }))
  else if (placedJobs.value.length) parts.push(t('places-count-jobs', { count: placedJobs.value.length }))
  return parts.join(' · ')
})

// ---- The map ----------------------------------------------------------------

/** The client the map is scoped to: the chosen client, or the client of
 *  the chosen site, so stepping from a client to one of its sites keeps the
 *  map on its sites. */
const scopeClientId = computed<number | null>(() => {
  if (selectedClient.value) return selectedClient.value.id
  if (!treeClients.value.length || selectedJob.value) return null
  return selectedSite.value?.client_id ?? null
})
/** A client in scope narrows the map to its sites. */
const clientSites = computed(() => {
  const id = scopeClientId.value
  return id != null ? sites.value.filter((s) => s.client_id === id) : null
})
const pins = computed(() =>
  shownSegment.value === 'jobs'
    ? jobPins.value
    : sitePins(clientSites.value ?? sites.value, locations.value, selectedSiteId.value, showArchived.value),
)
/** The pin that stands for the chosen row: a location with no pin of its
 *  own is shown by its site's. */
const selectedPin = computed<string | null>(() => {
  const key = pinOfRow(selected.value)
  if (!key) return null
  if (pins.value.some((p) => p.id === key)) return key
  const site = selectedSiteId.value
  return site != null && pins.value.some((p) => p.id === siteKey(site)) ? siteKey(site) : null
})
const mapLabel = computed(() => (shownSegment.value === 'jobs' ? t('places-map-jobs') : t('places-map-sites')))

// Choosing a place goes to it: the map centres on its pin, close enough to
// read the streets around it, and going back to the list returns to the
// view the person left. Scope drives the map, never the other way.
const map = ref<InstanceType<typeof LocationMap> | null>(null)
/** The view before the first place was chosen. */
let viewBefore: MapView | null = null
/** No closer than the tile host's data for an exact pin; an approximate one
 *  opens wide enough to show the street or town it stands for. */
const PLACE_ZOOM = 15

function goToSelected(): void {
  const m = map.value
  const pin = selectedPin.value ? pins.value.find((p) => p.id === selectedPin.value) : null
  if (!m || !pin) return
  const zoom = Math.min(PLACE_ZOOM, zoomForPrecision({ precision: pin.precision, placeConfirmed: pin.placeConfirmed, source: pin.source }))
  m.setView({ lat: pin.lat, lon: pin.lon }, Math.max(zoom, Math.round(m.view()?.zoom ?? 0)))
}

watch(
  selectedPin,
  (id, before) => {
    const m = map.value
    if (!m) return
    if (!opened) return openOnSelected()
    if (id) {
      if (!before) viewBefore = m.view()
      goToSelected()
    } else if (viewBefore) {
      m.setView(viewBefore.center, viewBefore.zoom)
      viewBefore = null
    }
  },
  { flush: 'post' },
)

/** A page opened on a chosen place (a link, a reload) goes to it once the
 *  map has a view and the place's pin has arrived; the list's view to
 *  return to is the one the map opened on. */
let opened = false
function openOnSelected(): void {
  if (opened) return
  const view = map.value?.view()
  if (!view) return
  if (!selected.value) {
    opened = true
    return
  }
  if (!selectedPin.value) return
  opened = true
  viewBefore = view
  goToSelected()
}
function onMapView(view: MapView & { bounds: MapBounds }): void {
  bounds.value = view.bounds
  openOnSelected()
}

/** The row the pointer is over lifts its pin; a pin under the pointer tints
 *  its row, or the first of the jobs it stands for. */
const highlightedPin = computed<string | null>({
  get: () => pinOfRow(highlighted.value),
  set: (id) => {
    if (!id || shownSegment.value !== 'jobs') highlighted.value = id
    else {
      const first = jobsAtPin(id)[0]
      highlighted.value = first != null ? jobKey(first) : id
    }
  },
})

/** A pin chosen on the map. In Jobs, a pin with one job chooses that job;
 *  a site's pin with several chooses the site, whose summary lists them. */
function onMapSelect(id: string | null): void {
  if (id === selectedPin.value) return
  if (id && shownSegment.value === 'jobs') {
    const here = jobsAtPin(id)
    if (here.length === 1 || (here.length > 1 && parseKey(id)?.kind === 'job')) return select(jobKey(here[0]))
  }
  select(id)
}

// ---- The summary ------------------------------------------------------------

const summary = computed(() => {
  const key = selected.value
  if (!key || selectedClient.value) return null
  const job = selectedJob.value
  if (job) {
    return {
      subject: key,
      name: job.suggested?.name ?? job.where ?? job.title,
      address: job.suggested?.address ?? null,
      placeConfirmed: null,
      inside: [],
      suggested: job.suggested ? { number: job.number, title: job.title, maps: job.suggested.maps } : undefined,
    }
  }
  const site = selectedSite.value
  const location = selectedLocation.value
  return {
    subject: key,
    name: location?.name ?? site?.name ?? '',
    address: site?.address ?? null,
    placeConfirmed: site?.place_confirmed ?? null,
    inside: site
      ? insideRows(
          locations.value.filter((l) => l.site_id === site.id),
          counts.value,
          location?.id ?? null,
        )
      : [],
  }
})
/** A chosen client in small: its sites, and what is at them. */
const clientSummary = computed(() => {
  const client = selectedClient.value
  if (!client) return null
  const mine = sites.value
    .filter((s) => s.client_id === client.id)
    .filter((s) => !s.archived_at)
    .sort((a, b) => a.name.localeCompare(b.name) || a.id - b.id)
  const rows: PlaceTreeRow[] = mine.map((s) => ({
    id: siteKey(s.id),
    level: 0,
    name: s.name,
    sub: [siteTown(s, t), countsText(counts.value.sites.get(s.id), t)].filter(Boolean).join(' · '),
  }))
  return {
    clientId: client.id,
    name: client.name,
    code: client.code,
    archived: !!client.archived_at,
    counts: groupCountsText(mine.map((s) => s.id), counts.value, t),
    sites: rows,
  }
})

/** Back from a location's summary goes to its site's, from a client's
 *  site to the client's, and from anything else to the list. */
const backTarget = computed(() => {
  if (selectedLocation.value && selectedSite.value) {
    return { key: siteKey(selectedSite.value.id), label: selectedSite.value.name }
  }
  const owner = selectedSite.value?.client_id
  const client = owner != null && treeClients.value.length ? clients.byId.value.get(owner) : null
  if (client && !selectedJob.value) return { key: clientKey(client.id), label: client.name }
  return { key: null, label: t('places-title') }
})

/** Something is chosen: the pane shows it in place of the list. */
const chosen = computed(() => summary.value != null || clientSummary.value != null)

// A client coming into scope fits the map to its sites, and leaving it fits
// every site again. Moving between one client's sites keeps the view. A
// chosen place wins: a client's site chosen from Find, a link or search
// brings its client into scope as well, and the map goes to the site.
watch(
  scopeClientId,
  (now, before) => {
    if (now === before) return
    void nextTick(() => {
      if (selectedPin.value) return
      map.value?.fit?.()
    })
  },
)

// ---- The phone sheet --------------------------------------------------------

const detent = ref<SheetDetent>(selected.value ? 'half' : 'peek')
// An empty page whose assets say where they are: the way to sort them is
// the page's content, so it isn't left under a peek.
watch(
  () => !hasSites.value && !hasJobs.value && typed.value.length > 0,
  (emptyWithTyped) => {
    if (emptyWithTyped && detent.value === 'peek') detent.value = 'half'
  },
  { immediate: true },
)
const sheetHeight = ref(0)
watch(selected, (key, before) => {
  if (key && key !== before) detent.value = 'half'
  else if (!key && detent.value === 'half') detent.value = 'peek'
})
/** The map ends just under the sheet's top edge, so it fits its pins in the
 *  part a person can see. Past half, the sheet covers it and it stays put. */
const mapBottom = computed(() => {
  const covered = detent.value === 'full' ? Math.round(sheetHeight.value * 0.56) : sheetHeight.value
  return `${Math.max(0, covered - 16)}px`
})

// ---- Adding a site, and its pin ---------------------------------------------

const formOpen = ref(false)
usePageCreateAction(() => {
  if (canEdit.value && !off.value) formOpen.value = true
})

function onSaved(site: Site): void {
  formOpen.value = false
  query.value = ''
  select(siteKey(site.id))
}

const pinOpen = ref(false)
const pinSaving = ref(false)
const pinError = ref<string | null>(null)
const pinStart = computed<LatLon | null>(() => {
  const location = selectedLocation.value
  if (location?.latitude != null && location.longitude != null) return { lat: location.latitude, lon: location.longitude }
  const site = selectedSite.value
  if (site?.latitude != null && site.longitude != null) return { lat: site.latitude, lon: site.longitude }
  const first = pins.value[0]
  return first ? { lat: first.lat, lon: first.lon } : null
})
const pinZoom = computed(() => {
  const place = selectedLocation.value?.latitude != null ? selectedLocation.value : selectedSite.value
  return place?.latitude != null ? 16 : pins.value.length ? 10 : 3
})

async function savePin(point: LatLon): Promise<void> {
  pinSaving.value = true
  pinError.value = null
  try {
    const location = selectedLocation.value
    if (location) await placesService.setLocationPin(location.id, { latitude: point.lat, longitude: point.lon })
    else if (selectedSiteId.value != null) await placesService.setSitePin(selectedSiteId.value, point.lat, point.lon)
    await queryCache.invalidateQueries({ key: ['places'] })
    pinOpen.value = false
  } catch (e) {
    pinError.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    pinSaving.value = false
  }
}

async function removePin(): Promise<void> {
  const location = selectedLocation.value
  if (!location) return
  pinSaving.value = true
  pinError.value = null
  try {
    await placesService.setLocationPin(location.id, null)
    await queryCache.invalidateQueries({ key: ['places'] })
    pinOpen.value = false
  } catch (e) {
    pinError.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    pinSaving.value = false
  }
}
</script>

<template>
  <PlacesOff v-if="off" />

  <div v-else class="flex h-full min-h-0 flex-col !overflow-hidden" data-testid="places-view">
    <!-- A phone with the map: the map is the page, the list is a sheet. -->
    <div v-if="phone && mapOn" class="relative min-h-0 flex-1 overflow-hidden" data-layout="phone-map">
      <div class="absolute inset-x-0 top-0" :style="{ bottom: mapBottom }">
        <LocationMap
          :selected="selectedPin"
          :pins="pins"
          selectable
          :cooperative="false"
          :tile-source="tileSource"
          :inset-bottom="16"
          ref="map"
          :label="mapLabel"
          @update:selected="onMapSelect"
          @view="onMapView"
          @status="openOnSelected"
        />
      </div>

      <PlacesSheet v-model:detent="detent" :label="$t('places-title')" @height="sheetHeight = $event">
        <template v-if="chosen" #trailing>
          <IconButton :label="$t('places-back-to-list')" icon="close" size="sm" :tooltip="false" @click="select(backTarget.key)" />
        </template>
        <div v-if="chosen" class="min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 pb-4">
          <ClientSummary v-if="clientSummary" v-bind="clientSummary" phone @select="select" />
          <PlaceSummary v-else-if="summary" v-bind="summary" phone :can-edit="canEdit" map-on @select="select" @move-pin="pinOpen = true" />
        </div>
        <PlacesList
          v-else
          v-model:query="query"
          v-model:segment="segment"
          v-model:show-archived="showArchived"
          v-model:only-on-map="onlyOnMap"
          v-model:only-homes="onlyHomes"
          :site-rows="siteRows"
          :job-groups="jobGroups"
          :has-sites="hasSites"
          :has-jobs="hasJobs"
          :selected="selected"
          :archived-count="archivedCount"
          :can-edit="canEdit"
          :peek="detent === 'peek'"
          :summary="countLine"
          :clients-link="canEdit && !clients.shown.value"
          :typed="typedSummary"
          :homes-to-name="homes.length"
          map-on
          touch
          @sort="sortOpen = true"
          @select="select"
          @toggle="toggle"
          @add="formOpen = true"
          @find-focus="detent = 'full'"
        />
      </PlacesSheet>
    </div>

    <div v-else class="flex min-h-0 flex-1" :data-layout="phone ? 'phone-list' : mapOn ? 'desktop-map' : 'desktop-list'">
      <!-- The pane: the list, or (where it stacks) the chosen place. -->
      <section
        class="flex min-h-0 shrink-0 flex-col bg-surface"
        :class="phone ? 'w-full' : 'w-[360px] border-r border-default'"
        :aria-label="$t('places-title')"
      >
        <template v-if="chosen && (phone || mapOn)">
          <button
            type="button"
            class="flex h-11 shrink-0 items-center gap-1 border-b border-default px-3 text-sm text-secondary hover:text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent"
            data-testid="places-back"
            @click="select(backTarget.key)"
          >
            <Icon name="chevronLeft" size="xs" /> {{ backTarget.label }}
          </button>
          <div class="min-h-0 flex-1 overflow-y-auto p-4">
            <ClientSummary v-if="clientSummary" v-bind="clientSummary" :phone="phone" @select="select" />
            <PlaceSummary v-else-if="summary" v-bind="summary" :phone="phone" :can-edit="canEdit" :map-on="mapOn" @select="select" @move-pin="pinOpen = true" />
          </div>
        </template>
        <PlacesList
          v-else
          v-model:query="query"
          v-model:segment="segment"
          v-model:show-archived="showArchived"
          v-model:only-on-map="onlyOnMap"
          v-model:only-homes="onlyHomes"
          class="pt-0"
          :site-rows="siteRows"
          :job-groups="jobGroups"
          :has-sites="hasSites"
          :has-jobs="hasJobs"
          :selected="selected"
          :highlighted="highlighted"
          :archived-count="archivedCount"
          :can-edit="canEdit"
          :map-on="mapOn"
          :touch="phone"
          :clients-link="canEdit && !clients.shown.value"
          :typed="typedSummary"
          :homes-to-name="homes.length"
          @sort="sortOpen = true"
          @select="select"
          @toggle="toggle"
          @hover="highlighted = $event"
          @add="formOpen = true"
        />
      </section>

      <!-- The rest of the page: the map, or with no map the chosen place. -->
      <div v-if="!phone && mapOn" class="min-w-0 flex-1" data-testid="places-map">
        <LocationMap
          v-model:highlighted="highlightedPin"
          :selected="selectedPin"
          :pins="pins"
          selectable
          :cooperative="false"
          :tile-source="tileSource"
          ref="map"
          :label="mapLabel"
          @update:selected="onMapSelect"
          @view="onMapView"
          @status="openOnSelected"
        />
      </div>
      <div v-else-if="!phone" class="min-w-0 flex-1 overflow-y-auto bg-surface" data-testid="places-detail">
        <div v-if="chosen" class="mx-auto flex w-full max-w-2xl flex-col p-8">
          <ClientSummary v-if="clientSummary" v-bind="clientSummary" @select="select" />
          <PlaceSummary v-else-if="summary" v-bind="summary" :can-edit="canEdit" @select="select" />
        </div>
        <p v-else-if="hasSites || hasJobs" class="px-8 py-5 text-sm text-secondary">{{ $t('places-choose') }}</p>
      </div>
    </div>

    <SiteFormModal :show="formOpen" @close="formOpen = false" @saved="onSaved" />
    <TypedLocationsModal v-if="canEdit" :show="sortOpen" :rows="typed" :sites="sites" @close="sortOpen = false" />
    <MovePinModal
      v-if="mapOn && tileSource && summary"
      :show="pinOpen"
      :name="summary.name"
      :tile-source="tileSource"
      :start="pinStart"
      :zoom="pinZoom"
      :removable="selectedLocation?.latitude != null"
      :saving="pinSaving"
      :error="pinError"
      @close="pinOpen = false"
      @save="savePin"
      @remove="removePin"
    />
  </div>
</template>
