<!--
A ticket's place (02-experience.md 6.1 and 8.2): a sidebar card on desktop,
and the block under the title on a phone, where the place is the second
thing a technician needs after what the job is.

It reads in the order someone at the door needs it: the map, the place, how
sure the pin is, then how to get there. One grid: the map, the lines and
the actions share the card's gutter. Two sizes: the place and its
secondary.

Three states. With a place: its copy, as chosen. With none: a suggestion,
read live and copied only on a tap (E3), so a home address isn't on a ticket
nobody put it on. The server picks it, in order: where the requester works,
else their client's only active site, else their own address when they have
no client. A client with several sites and no work site gives none, as a
wrong map is worse than none. With neither: nothing is drawn, and "Add
place" is in the ticket's details and menu.

A place that isn't a site's (an address or a pin) carries the home marker:
typed addresses and pins start as someone's home, and staff can say "this
is a business". A site's place takes the site's answer, and a copy of a
person's home address stays a home.

Staff only. A requester's ticket never mounts this, and the API answers
them as it would for a ticket with no place.
-->
<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useFluent } from 'fluent-vue'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import { listUserAddresses, listUserPhones, type UserAddress } from '@nosdesk/core/services/userContactService'
import { useToastStore } from '@nosdesk/core/stores/toast'
import type { SiteRow, SuggestedSite, TicketPlace, TicketPlaceSuggestion } from '@nosdesk/core/types/places'
import { formatDate } from '@nosdesk/core/utils/dateUtils'
import LinkButton from '@/components/common/LinkButton.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import type { MapPin } from '@/components/location/types'
import PlacePath, { type PathPart } from '@/components/places/PlacePath.vue'
import PlacePickerHost from '@/components/places/picker/PlacePickerHost.vue'
import { rememberPlace } from '@/components/places/picker/recentPlaces'
import {
  addressLine,
  addressName,
  ticketPlaceBody,
  type PinChoice,
  type PlaceChoice,
  type TypedChoice,
} from '@/components/places/picker/pickerModel'
import { approximateWordsOf, isApproximate, mapsHrefOf } from '@/components/places/placeBrief'
import { countsText, pinOf, type Translate } from '@/components/places/placesModel'
import { TEXT_ACTION } from '@/components/places/styles'
import { usePlacesMap } from '@/composables/usePlacesMap'
import { useWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useAuthStore } from '@/stores/auth'
import { useClients } from '@/composables/useClients'
import { useSyncActions } from '@/composables/useSyncActions'
import { useAggregate, useEntity } from '@nosdesk/core/sync/composables'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { openExternalUrl } from '@/platform'
import { extractErrorMessage } from '@/utils/errors'
import Icon from '@/components/common/Icon.vue'
import SectionCard from '@/components/common/SectionCard.vue'

const props = defineProps<{
  ticketId: number
  ticketNumber: number
  requesterUuid?: string | null
  requesterName?: string | null
  /** A closed or merged ticket: its place is what was true on the day and
   *  never changes. */
  readonly?: boolean
  /** The block under the title on a phone: no card, one filled button. */
  phone?: boolean
}>()

const { $t } = useFluent()
const t = $t as Translate
const toast = useToastStore()
const cache = useWorkspaceQueryCache()
const { mapOn, tileSource } = usePlacesMap()

// ---- What the ticket holds --------------------------------------------------

/** Staff only, and nothing while the Places area is off. Held here as well
 *  as where the card is mounted: a requester asks the server nothing. */
const auth = useAuthStore()
const { isOff } = useWorkspaceFeatures()
const allowed = computed(() => auth.isTechnician && !isOff('places'))

const placeQuery = useWorkspaceQuery({
  key: () => placesKeys.ticketPlace(props.ticketId),
  query: () => placesService.getTicketPlace(props.ticketId),
  enabled: () => allowed.value,
})
const place = computed<TicketPlace | null>(() => (allowed.value ? (placeQuery.data.value ?? null) : null))
/** The first answer is in: until then nothing is drawn, so a suggestion
 *  never flashes on a ticket that has a place. */
const settled = computed(() => allowed.value && placeQuery.data.value !== undefined)

const briefQuery = useWorkspaceQuery({
  key: () => placesKeys.ticketPlaceBrief(props.ticketId),
  query: () => placesService.ticketPlaceBrief(props.ticketId),
  enabled: () => place.value !== null,
})
const brief = computed(() => (place.value ? (briefQuery.data.value ?? null) : null))

function refresh(): void {
  void cache.invalidateQueries({ key: placesKeys.ticketPlace(props.ticketId) })
  void cache.invalidateQueries({ key: placesKeys.ticketPlaceBrief(props.ticketId) })
}

useSyncActions(
  (actions) => {
    if (actions.some((a) => (a.data as { ticket_id?: number }).ticket_id === props.ticketId)) refresh()
  },
  { aggregates: ['ticket_place'], debounceMs: 250 },
)

// ---- The suggestion ---------------------------------------------------------

const suggesting = computed(() => settled.value && place.value === null && !props.readonly)

/** One key for the read and for asking again: the ticket's, and whose. */
const suggestionKey = () => [...placesKeys.ticketPlaceSuggestion(props.ticketId), props.requesterUuid ?? '']

/** What the server suggests: a site (where the requester works, or their
 *  client's only active site), their own address, or nothing. */
const suggestionQuery = useWorkspaceQuery({
  key: suggestionKey,
  query: (): Promise<TicketPlaceSuggestion> =>
    placesService.ticketPlaceSuggestion(props.ticketId).catch(() => ({ kind: 'none' as const })),
  enabled: () => suggesting.value,
})
const suggestionKind = computed(() => (suggesting.value ? (suggestionQuery.data.value?.kind ?? null) : null))
const suggestedSite = computed<SuggestedSite | null>(() => {
  const s = suggesting.value ? suggestionQuery.data.value : undefined
  return s && (s.kind === 'work_site' || s.kind === 'client_site') ? s : null
})

/** A site, a client, a location or the requester changed: what is
 *  suggested may have too. */
useSyncActions(
  (actions) => {
    if (!suggesting.value) return
    const uuid = props.requesterUuid
    if (actions.some((a) => a.aggregate !== 'user' || (uuid != null && a.aggregate_id === uuid))) {
      void cache.invalidateQueries({ key: suggestionKey() })
    }
  },
  { aggregates: ['site', 'site_location', 'client', 'user'], debounceMs: 500 },
)

const addressesQuery = useWorkspaceQuery({
  key: () => ['places', 'picker', 'addresses', props.requesterUuid ?? ''],
  // Someone who can't read the person's contact details gets no
  // suggestion, not an error.
  query: (): Promise<UserAddress[]> => listUserAddresses(props.requesterUuid!).catch(() => []),
  enabled: () => !!props.requesterUuid && suggestionKind.value === 'own_address',
})
/** The requester's primary address, else their first, when the server
 *  says to suggest it: read live, so it follows the address until someone
 *  copies it. */
const suggestedAddress = computed<UserAddress | null>(() => {
  if (suggestionKind.value !== 'own_address') return null
  const list = Array.isArray(addressesQuery.data.value) ? addressesQuery.data.value : []
  const usable = list.filter((a) => addressLine(a))
  return usable.find((a) => a.is_primary) ?? usable[0] ?? null
})

/** Whatever will be suggested is known, so neither a suggestion nor Add
 *  place flashes in before the requester's client is. */
const suggestionSettled = computed(() => {
  if (!settled.value) return false
  if (!suggesting.value) return true
  const kind = suggestionKind.value
  if (kind === null) return false
  if (kind !== 'own_address' || !props.requesterUuid) return true
  return addressesQuery.data.value !== undefined
})

const phonesQuery = useWorkspaceQuery({
  key: () => ['places', 'ticket-card', 'phones', props.requesterUuid ?? ''],
  query: () => listUserPhones(props.requesterUuid!).catch(() => []),
  enabled: () =>
    !!props.phone && !!props.requesterUuid && (place.value !== null || suggestedSite.value !== null || suggestedAddress.value !== null),
})
const call = computed(() => {
  const list = Array.isArray(phonesQuery.data.value) ? phonesQuery.data.value : []
  const number = (list.find((p) => p.is_primary) ?? list[0])?.phone
  if (!number) return null
  const first = props.requesterName?.trim().split(/\s+/)[0]
  return { href: `tel:${number.replace(/[^\d+]/g, '')}`, label: first ? t('ticket-place-call', { name: first }) : t('ticket-place-call-plain') }
})

// ---- What is shown ----------------------------------------------------------

interface Shown {
  /** The site and location as links, when the place is one. */
  path: PathPart[] | null
  address: string | null
  /** Why the pin is approximate. Never shown without its reason. */
  reason: string | null
  pin: MapPin | null
  maps: string | null
  /** "Suggested: Priya's home address". */
  suggested: string | null
}

const firstName = computed(() => props.requesterName?.trim().split(/\s+/)[0] || null)

/** Why a site is suggested, in words. */
function suggestedSiteWords(site: SuggestedSite): string {
  if (site.kind === 'work_site') {
    return firstName.value ? t('ticket-place-suggested-work', { name: firstName.value }) : t('ticket-place-suggested-work-plain')
  }
  return site.client ? t('ticket-place-suggested-client-site', { client: site.client.name }) : t('ticket-place-suggested-client-site-plain')
}

const shown = computed<Shown | null>(() => {
  const p = place.value
  if (p) {
    // The path as chosen. The site links to its page while the reader can
    // open it, archived or not (staff restore it there); a deleted site,
    // or one the reader can't open, stays as plain text (6.2).
    const names = p.label ? p.label.split(' › ') : null
    const sitePage = brief.value?.hand_off.place_page ?? null
    const path = names
      ? names.map((name, i) => ({ name, to: i === 0 && sitePage && p.site_id != null ? `/places/${p.site_id}` : undefined }))
      : null
    return {
      path,
      address: p.address,
      reason: approximateWordsOf(p, p.city, t),
      pin: pinOf(`job:${p.ticket_id}`, p.label ?? p.address ?? t('ticket-place-heading'), p, p.address, p.city),
      maps: mapsHrefOf(p, p.address),
      suggested: null,
    }
  }
  const site = suggestedSite.value
  if (site) {
    // A live, active site: its page opens.
    const names = site.label ? site.label.split(' › ') : null
    return {
      path: names ? names.map((name, i) => ({ name, to: i === 0 ? `/places/${site.site_id}` : undefined })) : null,
      address: site.address,
      reason: approximateWordsOf(site, site.city, t),
      pin: pinOf(`job:${props.ticketId}`, site.label ?? site.address ?? t('ticket-place-heading'), site, site.address, site.city),
      maps: mapsHrefOf(site, site.address),
      suggested: suggestedSiteWords(site),
    }
  }
  const s = suggestedAddress.value
  if (!s) return null
  const line = addressLine(s)
  const point = {
    latitude: s.pin?.latitude ?? null,
    longitude: s.pin?.longitude ?? null,
    precision: s.pin?.precision ?? null,
    place_confirmed: s.pin?.place_confirmed ?? null,
  }
  const first = firstName.value
  const kind = addressName(s, t).toLocaleLowerCase()
  return {
    path: null,
    address: line,
    reason: approximateWordsOf(point, s.city, t),
    pin: pinOf(`job:${props.ticketId}`, line, point, line, s.city),
    maps: mapsHrefOf(point, line),
    suggested: first ? t('ticket-place-suggested', { name: first, kind }) : t('ticket-place-suggested-plain', { kind }),
  }
})

/** A pin that isn't house-level opens wider, so the street or the town it
 *  stands for is in view. */
const mapZoom = computed(() => {
  const pin = shown.value?.pin
  if (!pin) return null
  return isApproximate({ latitude: pin.lat, longitude: pin.lon, precision: pin.source === 'manual' ? 'manual' : pin.precision, place_confirmed: pin.placeConfirmed }) ? null : 15
})

/** The site's page, or for an unnamed address the job among Places' jobs. */
const placePage = computed(() => {
  const p = place.value
  if (!p) return null
  if (p.site_id != null) return brief.value?.hand_off.place_page ?? null
  return { path: '/places', query: { show: 'jobs', job: String(p.ticket_id) } }
})

/** What is known about the place, as the way in to it: at a site, what is
 *  there now; at an address, how many other jobs have been there. */
const here = computed(() => {
  const b = brief.value
  if (!b || !place.value) return null
  if (place.value.site_id != null) {
    const c = b.here_now.counts
    return countsText({ assets: c.assets, tickets: c.open_tickets }, t, c.standins) || null
  }
  return b.before.jobs > 0 ? t('ticket-place-earlier-jobs', { count: b.before.jobs }) : null
})

/** The site moved since the copy: ask, and change nothing until someone
 *  answers (E4, A7). Keep is the ticket's answer, held by the server, so
 *  once anyone gives it the place stops carrying `site_moved` for every
 *  agent until the site moves again. */
const moved = computed(() => {
  const m = place.value?.site_moved
  if (!m || props.readonly) return null
  const site = place.value?.label?.split(' › ')[0] ?? t('ticket-place-the-site')
  return { at: m.at, text: t('ticket-place-site-moved', { site, date: formatDate(m.at, 'monthDay') }) }
})

// ---- Writes -----------------------------------------------------------------

const busy = ref(false)

async function write(run: () => Promise<TicketPlace | void>, failed: string): Promise<void> {
  if (busy.value) return
  busy.value = true
  try {
    const result = await run()
    cache.setQueryData(placesKeys.ticketPlace(props.ticketId), result ?? null)
    void cache.invalidateQueries({ key: placesKeys.ticketPlaceBrief(props.ticketId) })
  } catch (e) {
    toast.error(extractErrorMessage(e, t(failed)))
    refresh()
  } finally {
    busy.value = false
  }
}

/** Copy the suggestion onto the ticket: a site is linked (and its
 *  location), as choosing it in the picker would; an address is copied. */
function useSuggestion(): void {
  const site = suggestedSite.value
  if (site) {
    rememberPlace(site.site_id, site.location_id)
    const body = site.location_id == null ? { site_id: site.site_id } : { site_id: site.site_id, location_id: site.location_id }
    void write(() => placesService.setTicketPlace(props.ticketId, body), 'ticket-place-save-failed')
    return
  }
  const s = suggestedAddress.value
  if (s) void write(() => placesService.setTicketPlace(props.ticketId, { address_id: s.id }), 'ticket-place-save-failed')
}

// ---- The home marker --------------------------------------------------------

/** On a place that isn't a site's (an address or a pin): whether it is
 *  treated as someone's home. A site's place takes the site's answer, and
 *  a copy of a person's home address stays a home, so neither offers it.
 *  The server refuses both too. */
const marker = computed<{ home: boolean } | null>(() => {
  const p = place.value
  if (!p || p.site_id != null || props.readonly) return null
  if (p.origin === 'person_address' && p.origin_type === 'home') return null
  return { home: p.residential }
})
const markerHintId = useId()

function setMarker(home: boolean): void {
  void write(() => placesService.markTicketPlace(props.ticketId, home), 'ticket-place-marker-failed')
}

function remove(): void {
  void write(() => placesService.clearTicketPlace(props.ticketId), 'ticket-place-remove-failed')
}

function update(): void {
  void write(() => placesService.refreshTicketPlace(props.ticketId), 'ticket-place-save-failed')
}

function keep(): void {
  void write(() => placesService.keepTicketPlace(props.ticketId), 'ticket-place-save-failed')
}

// ---- The picker -------------------------------------------------------------

const pickerOpen = ref(false)
const pickerAnchor = ref<HTMLElement | null>(null)
/** Open on the map, to move the pin of the address the job already has. */
const movingPin = ref(false)

function openPicker(anchor?: HTMLElement | null, pin = false): void {
  if (props.readonly || !allowed.value) return
  movingPin.value = pin
  pickerAnchor.value = anchor ?? pickerAnchor.value
  pickerOpen.value = true
}

/** The job's own address, when it has no name: the picker offers to name
 *  it, which makes it a site with the address and the pin it already has. */
const nameable = computed<TypedChoice | PinChoice | null>(() => {
  const p = place.value
  if (!p || p.site_id != null || props.readonly) return null
  const pin = p.latitude != null && p.longitude != null ? { latitude: p.latitude, longitude: p.longitude } : null
  if (!p.address) {
    return pin ? { kind: 'pin', ...pin, label: t('place-picker-dropped-pin') } : null
  }
  return {
    kind: 'typed',
    text: p.street ?? p.address,
    label: p.address,
    parts: { street: p.street, city: p.city, region: p.region, postal_code: p.postal_code, country: p.country },
    residential: p.residential,
    // Only a pin someone set is carried over: a geocoded one is found again.
    pin: p.precision === 'manual' && pin ? pin : undefined,
  }
})

function onChoose(choice: PlaceChoice): void {
  pickerOpen.value = false
  const p = place.value
  // A moved pin keeps the address it is the pin of.
  const moved = movingPin.value && choice.kind === 'pin' && p?.address
    ? {
        address: { street: p.street, city: p.city, region: p.region, postal_code: p.postal_code, country: p.country },
        pin: { latitude: choice.latitude, longitude: choice.longitude },
        residential: p.residential,
      }
    : null
  void write(() => placesService.setTicketPlace(props.ticketId, moved ?? ticketPlaceBody(choice)), 'ticket-place-save-failed')
}

function openMaps(): void {
  if (shown.value?.maps) void openExternalUrl(shown.value.maps)
}

/** An approximate pin on an unnamed address can be put right from here. A
 *  site's pin is moved on the site's page, for every job at once. */
const canMovePin = computed(
  () => !props.readonly && mapOn.value && !!place.value && place.value.site_id == null && !!shown.value?.reason,
)
const requester = computed(() =>
  props.requesterUuid ? { uuid: props.requesterUuid, name: props.requesterName?.trim() || t('ticket-place-the-requester') } : null,
)

/** Whose sites the picker lists: the ticket's client, else the
 *  requester's, once the workspace has clients. They come above the
 *  requester's own addresses when the requester belongs to a client
 *  (02-experience 6.3): their job is likelier at a site than at home. */
const clients = useClients()
const ticketRow = useEntity<{ client_id?: number | null }>('ticket', () => props.ticketId)
const requesterRow = useEntity<{ client_id?: number | null }>('user', () => props.requesterUuid ?? null)
const poolSites = useAggregate<SiteRow>('site')
const pickerClient = computed(() => {
  if (!clients.shown.value) return null
  const id = ticketRow.value?.client_id ?? requesterRow.value?.client_id ?? null
  const client = id == null ? null : clients.byId.value.get(id)
  if (!client) return null
  return {
    id: client.id,
    name: client.name,
    siteIds: poolSites.value.filter((s) => s.client_id === client.id).map((s) => s.id),
    leads: requesterRow.value?.client_id != null,
  }
})

defineExpose({
  /** Open the picker from the ticket's menu, when no card is drawn. */
  openPicker,
  /** Whether the ticket has a place, for the menu's wording. */
  hasPlace: computed(() => place.value !== null),
  /** Settled with no place and nothing to suggest, so no card is drawn:
   *  the details card offers Add place instead. */
  addable: computed(() => suggestionSettled.value && !shown.value && !props.readonly),
  remove,
})
</script>

<template>
  <component
    :is="phone ? 'section' : SectionCard"
    v-if="shown"
    v-bind="phone ? { 'aria-label': t('ticket-place-heading') } : { contentPadding: 'p-4' }"
    class="print:hidden"
    data-testid="ticket-place"
    :data-state="place ? 'placed' : 'suggested'"
  >
    <template v-if="!phone" #title>{{ $t('ticket-place-heading') }}</template>
    <template v-if="!phone && place && !readonly" #headerActions>
      <button
        type="button"
        class="shrink-0 rounded p-1 text-tertiary transition-colors hover:bg-status-error/20 hover:text-status-error disabled:opacity-50"
        :disabled="busy"
        :title="$t('ticket-place-remove')"
        :aria-label="$t('ticket-place-remove')"
        data-testid="ticket-place-remove"
        @click="remove"
      >
        <Icon name="close" />
      </button>
    </template>

    <div class="flex flex-col gap-3">
      <!-- 16:9, one pin, and no gestures: the page scrolls over it. Not
           drawn at all while the workspace's map is off. -->
      <component
        :is="placePage ? 'RouterLink' : 'div'"
        v-if="mapOn && tileSource && shown.pin"
        v-bind="placePage ? { to: placePage, 'aria-label': t('ticket-place-open-place') } : {}"
        class="block aspect-video max-h-64 w-full overflow-hidden border border-default"
        :class="phone ? 'rounded-xl' : 'rounded-lg'"
        data-testid="ticket-place-map"
      >
        <LocationMap
          :pins="[shown.pin]"
          :interactive="false"
          :tile-source="tileSource"
          :fallback-foot="false"
          :approximate-chip="false"
          :zoom="mapZoom"
          :label="$t('places-map-of', { name: shown.pin.label })"
        />
      </component>

      <div class="flex flex-col gap-0.5">
        <!-- A suggestion says whose it is, with the way to another beside
             it: three actions don't fit under the address on a phone. -->
        <p v-if="shown.suggested" class="flex items-baseline justify-between gap-3 text-secondary" :class="phone ? 'text-sm' : 'text-xs'">
          <span class="min-w-0">{{ shown.suggested }}</span>
          <button
            type="button"
            class="shrink-0"
            :class="TEXT_ACTION"
            aria-haspopup="dialog"
            :aria-expanded="pickerOpen"
            data-testid="ticket-place-change"
            @click="openPicker($event.currentTarget as HTMLElement)"
          >
            {{ $t('ticket-place-change') }}
          </button>
        </p>
        <p v-if="shown.path" class="font-medium text-primary [overflow-wrap:anywhere]" :class="phone ? 'text-base' : 'text-sm'">
          <PlacePath :parts="shown.path" />
        </p>
        <p
          v-if="shown.address"
          class="[overflow-wrap:anywhere]"
          :class="[shown.path ? 'text-secondary' : 'font-medium text-primary', phone ? 'text-base' : shown.path ? 'text-xs' : 'text-sm']"
        >{{ shown.address }}</p>
        <p v-else-if="!shown.path" class="font-medium text-primary" :class="phone ? 'text-base' : 'text-sm'">{{ $t('ticket-place-pin-only') }}</p>
        <!-- How sure the pin is, and beside it the way to put it right. -->
        <p v-if="shown.reason" class="flex flex-wrap items-baseline gap-x-3 text-secondary" :class="phone ? 'text-sm' : 'text-xs'">
          <span data-testid="ticket-place-approximate">{{ shown.reason }}</span>
          <button
            v-if="canMovePin"
            type="button"
            :class="TEXT_ACTION"
            data-testid="ticket-place-move-pin"
            @click="openPicker($event.currentTarget as HTMLElement, true)"
          >
            {{ $t('places-move-pin') }}
          </button>
        </p>
      </div>

      <!-- The site has moved since this was copied: nothing changes until
           someone answers. -->
      <div v-if="moved" class="flex flex-col gap-1 border-t border-default pt-3" role="status" data-testid="ticket-place-moved">
        <p class="text-primary" :class="phone ? 'text-base' : 'text-sm'">{{ moved.text }}</p>
        <div class="flex items-center gap-x-5" :class="phone ? 'text-base' : 'text-sm'">
          <button type="button" :class="[TEXT_ACTION, phone && 'min-h-11']" :disabled="busy" data-testid="ticket-place-update" @click="update">{{ $t('ticket-place-update') }}</button>
          <button type="button" :class="[TEXT_ACTION, phone && 'min-h-11']" :disabled="busy" data-testid="ticket-place-keep" @click="keep">{{ $t('ticket-place-keep') }}</button>
        </div>
      </div>

      <!-- One filled button on a phone; the rest are said in words beside
           it, never on a row of their own. -->
      <div class="flex flex-wrap items-center gap-x-5 gap-y-1" :class="phone ? 'text-base' : 'text-sm'">
        <template v-if="shown.maps">
          <LinkButton v-if="phone" :href="shown.maps" data-testid="ticket-place-maps" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</LinkButton>
          <a v-else :href="shown.maps" :class="TEXT_ACTION" target="_blank" rel="noopener noreferrer" data-testid="ticket-place-maps" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</a>
        </template>
        <button v-if="shown.suggested" type="button" :class="[TEXT_ACTION, phone && 'min-h-11']" :disabled="busy" data-testid="ticket-place-use" @click="useSuggestion">
          {{ $t('ticket-place-use') }}
        </button>
        <a v-else-if="phone && call" :href="call.href" :class="[TEXT_ACTION, 'flex min-h-11 items-center']">{{ call.label }}</a>
        <button
          v-if="!readonly && !shown.suggested"
          type="button"
          class="ml-auto"
          :class="[TEXT_ACTION, phone && 'min-h-11']"
          aria-haspopup="dialog"
          :aria-expanded="pickerOpen"
          data-testid="ticket-place-change"
          @click="openPicker($event.currentTarget as HTMLElement)"
        >
          {{ $t('ticket-place-change') }}
        </button>
      </div>

      <!-- The home marker: what it changes, said under it. -->
      <div v-if="marker" class="flex flex-col gap-0.5 border-t border-default pt-3" data-testid="ticket-place-marker">
        <p class="flex flex-wrap items-baseline gap-x-3 text-secondary" :class="phone ? 'text-sm' : 'text-xs'">
          <span data-testid="ticket-place-marker-state">{{ marker.home ? $t('ticket-place-marker-home') : $t('ticket-place-marker-business') }}</span>
          <button
            type="button"
            :class="[TEXT_ACTION, phone && 'min-h-11']"
            :disabled="busy"
            :aria-describedby="markerHintId"
            data-testid="ticket-place-marker-toggle"
            @click="setMarker(!marker.home)"
          >
            {{ marker.home ? $t('ticket-place-mark-business') : $t('ticket-place-mark-home') }}
          </button>
        </p>
        <p :id="markerHintId" class="text-tertiary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('ticket-place-marker-hint') }}</p>
      </div>

      <RouterLink
        v-if="here && placePage"
        :to="placePage"
        class="flex items-center justify-between gap-2 border-t border-default text-secondary hover:text-primary"
        :class="phone ? 'min-h-11 text-sm' : 'pt-3 text-xs'"
        data-testid="ticket-place-here"
      >
        <span>{{ here }}</span>
        <span aria-hidden="true">›</span>
      </RouterLink>
    </div>
  </component>

  <PlacePickerHost
    :open="pickerOpen"
    :anchor="pickerAnchor"
    accepts="any"
    :requester="requester"
    :client="pickerClient"
    :current="place"
    :back-label="`#${ticketNumber}`"
    :nameable="movingPin ? null : nameable"
    :start-at="movingPin ? 'pin' : 'list'"
    @close="pickerOpen = false"
    @choose="onChoose"
  />
</template>
