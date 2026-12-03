<!--
A ticket's place (02-experience.md 6.1 and 8.2): a sidebar card on desktop,
and the block under the title on a phone, where the place is the second
thing a technician needs after what the job is.

It reads in the order someone at the door needs it: the map, the place, how
sure the pin is, then how to get there. One grid: the map, the lines and
the actions share the card's gutter. Two sizes: the place and its
secondary.

Three states. With a place: its copy, as chosen. With none, and a requester
who has an address: that address as a suggestion, read live and copied only
on a tap (E3), so a home address isn't on a ticket nobody put it on. With
neither: nothing is drawn, and "Add place" is in the ticket's menu.

Staff only. A requester's ticket never mounts this, and the API answers
them as it would for a ticket with no place.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import { listUserAddresses, listUserPhones, type UserAddress } from '@nosdesk/core/services/userContactService'
import { useToastStore } from '@nosdesk/core/stores/toast'
import type { SiteRow, TicketPlace } from '@nosdesk/core/types/places'
import { formatDate } from '@nosdesk/core/utils/dateUtils'
import LinkButton from '@/components/common/LinkButton.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import type { MapPin } from '@/components/location/types'
import PlacePath, { type PathPart } from '@/components/places/PlacePath.vue'
import PlacePickerHost from '@/components/places/picker/PlacePickerHost.vue'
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

const addressesQuery = useWorkspaceQuery({
  key: () => ['places', 'picker', 'addresses', props.requesterUuid ?? ''],
  // Someone who can't read the person's contact details gets no
  // suggestion, not an error.
  query: (): Promise<UserAddress[]> => listUserAddresses(props.requesterUuid!).catch(() => []),
  enabled: () => !!props.requesterUuid && settled.value && place.value === null && !props.readonly,
})
/** The requester's primary address, else their first: read live, so it
 *  follows the address until someone copies it. */
const suggestion = computed<UserAddress | null>(() => {
  if (place.value || !settled.value || props.readonly) return null
  const list = Array.isArray(addressesQuery.data.value) ? addressesQuery.data.value : []
  const usable = list.filter((a) => addressLine(a))
  return usable.find((a) => a.is_primary) ?? usable[0] ?? null
})

const phonesQuery = useWorkspaceQuery({
  key: () => ['places', 'ticket-card', 'phones', props.requesterUuid ?? ''],
  query: () => listUserPhones(props.requesterUuid!).catch(() => []),
  enabled: () => !!props.phone && !!props.requesterUuid && (place.value !== null || suggestion.value !== null),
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

const shown = computed<Shown | null>(() => {
  const p = place.value
  if (p) {
    // The path as chosen. A site that is still there links to its page;
    // one deleted or archived away from the reader stays as plain text.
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
  const s = suggestion.value
  if (!s) return null
  const line = addressLine(s)
  const point = {
    latitude: s.pin?.latitude ?? null,
    longitude: s.pin?.longitude ?? null,
    precision: s.pin?.precision ?? null,
    place_confirmed: s.pin?.place_confirmed ?? null,
  }
  const first = props.requesterName?.trim().split(/\s+/)[0]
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

function useSuggestion(): void {
  const s = suggestion.value
  if (s) void write(() => placesService.setTicketPlace(props.ticketId, { address_id: s.id }), 'ticket-place-save-failed')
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

/** Whose sites lead the picker: the ticket's client, else the
 *  requester's, once the workspace has clients. */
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
  }
})

defineExpose({
  /** Open the picker from the ticket's menu, when no card is drawn. */
  openPicker,
  /** Whether the ticket has a place, for the menu's wording. */
  hasPlace: computed(() => place.value !== null),
  /** Settled with no place and nothing to suggest, so no card is drawn:
   *  the details card offers Add place instead. */
  addable: computed(() => settled.value && !shown.value && !props.readonly),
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
