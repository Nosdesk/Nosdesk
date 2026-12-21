<!--
The place picker: one component for a ticket's place, an asset's place, a
move and a stand-in (02-experience.md 6.3). A pushed page on a phone, a
420 px popover on desktop; `PlacePickerHost` is the surface, this is what
is in it.

The grid: one gutter (16 px on a phone, 12 px on desktop) that the field,
the headings and every row sit on. Two sizes a surface: the row and its
secondary. On a phone a row is two lines at 44 px; on desktop the name and
its detail share a line on two columns.

Steps: the list (suggestions, or Find as someone types, or the addresses a
search found), "Where at {site}?" for a site with locations inside, a pin
dropped on the map, and a name for an address that has to become a site.
Each step past the list has one filled button and a way back.

When the place being changed is an address or a pin of its own, the foot of
the list also says whether that is someone's home.
-->
<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { useAggregate, useEntity } from '@nosdesk/core/sync/composables'
import { locationService, type LocationSearchResult } from '@nosdesk/core/services/locationService'
import { placesService } from '@nosdesk/core/services/placesService'
import { listUserAddresses, type UserAddress } from '@nosdesk/core/services/userContactService'
import type { SiteLocationRow, SiteRow } from '@nosdesk/core/types/places'
import type { LatLon } from '@nosdesk/core/utils/mapTiles'
import { getDateConfig } from '@nosdesk/core/utils/dateUtils'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import ClientPicker from '@/components/clients/ClientPicker.vue'
import { useClients } from '@/composables/useClients'
import { usePlacesMap } from '@/composables/usePlacesMap'
import { useWhereIAm } from '@/composables/useWhereIAm'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { extractErrorMessage } from '@/utils/errors'
import { PLACES_SITE_LIST_KEY } from '@/composables/usePlaces'
import type { Translate } from '../placesModel'
import { TEXT_ACTION } from '../styles'
import {
  candidateRows,
  countryName,
  declinedView,
  findGroups,
  keepsTyped,
  needsName,
  offersSites,
  pinRow,
  pinStart,
  siteChoice,
  siteFromChoice,
  suggestionGroups,
  typedChoice,
  whereRows,
  type PickerAccepts,
  type PickerGroup,
  type PickerRow,
  type PlaceChoice,
  type SiteChoice,
} from './pickerModel'
import { readRecentPlaces, readSearchCountry, rememberPlace, rememberSearchCountry } from './recentPlaces'

const props = withDefaults(
  defineProps<{
    /** Any place (a ticket), only a site or a location inside one, or
     *  only an address or a pin. */
    accepts?: PickerAccepts
    /** Whose group leads the list, on a ticket: where they work, then
     *  their addresses. */
    requester?: { uuid: string; name: string } | null
    /** The requester's client and its sites, once clients exist. A site
     *  named here is made for it, unless changed. `leads` puts its sites
     *  above the requester's own addresses: the requester is its person. */
    client?: { id?: number; name: string; siteIds: number[]; leads?: boolean } | null
    /** The site the picker opened from: it leads, so a location inside it
     *  is two taps away. */
    nearSiteId?: number | null
    /** The place being changed, for where a dropped pin starts. */
    current?: { latitude: number | null; longitude: number | null } | null
    /** A pushed page: 44 px rows, the action in the app bar. */
    phone?: boolean
    /** The page behind, for the phone's back control ("#412", "Camera 2"). */
    backLabel?: string
    /** The job's own unnamed address: the list offers to name it, which
     *  makes it a site that can be picked again. */
    nameable?: Exclude<PlaceChoice, SiteChoice> | null
    /** Open on the map (Move pin): the pin is the whole errand, and back
     *  closes. */
    startAt?: 'list' | 'pin'
    /** Whether the place being changed is treated as someone's home, when
     *  that is for staff to say; null leaves the question out. */
    home?: boolean | null
    /** Only sites this keeps are offered (and the locations inside them):
     *  where a person works can't be a home or another client's site. */
    siteFits?: ((site: SiteRow) => boolean) | null
  }>(),
  {
    accepts: 'any',
    requester: null,
    client: null,
    nearSiteId: null,
    current: null,
    phone: false,
    backLabel: '',
    nameable: null,
    startAt: 'list',
    home: null,
    siteFits: null,
  },
)

const emit = defineEmits<{
  choose: [choice: PlaceChoice]
  close: []
  /** The place being changed is someone's home, or isn't. */
  mark: [home: boolean]
}>()

const { $t } = useFluent()
const t = $t as Translate
const { mapOn, tileSource } = usePlacesMap()
const cache = useWorkspaceQueryCache()

const poolSites = useAggregate<SiteRow>('site')
const poolLocations = useAggregate<SiteLocationRow>('site_location')
/** What the list and Find offer: no site while only an address will do. */
const sites = computed(() => {
  if (!offersSites(props.accepts)) return []
  const fits = props.siteFits
  return fits ? poolSites.value.filter((s) => fits(s)) : poolSites.value
})
const locations = computed(() => {
  if (!offersSites(props.accepts)) return []
  if (!props.siteFits) return poolLocations.value
  const kept = new Set(sites.value.map((s) => s.id))
  return poolLocations.value.filter((l) => kept.has(l.site_id))
})
const clients = useClients()
/** Each site's client by name, once the workspace has clients. */
const clientName = computed(() => (clients.shown.value ? clients.nameOf : undefined))

const addressesQuery = useWorkspaceQuery({
  key: () => ['places', 'picker', 'addresses', props.requester?.uuid ?? ''],
  // Someone who can't read the person's contact details gets no
  // suggestion, not an error.
  query: (): Promise<UserAddress[]> => listUserAddresses(props.requester!.uuid).catch(() => []),
  enabled: () => !!props.requester,
})
const addresses = computed<UserAddress[]>(() =>
  Array.isArray(addressesQuery.data.value) ? addressesQuery.data.value : [],
)

/** Where the requester works, from their row in the pool: staff are sent
 *  it, so it leads the requester's group with no request of its own. */
const requesterRow = useEntity<{ work_site_id?: number | null; work_location_id?: number | null }>(
  'user',
  () => props.requester?.uuid ?? null,
)
const workSite = computed(() => {
  const siteId = requesterRow.value?.work_site_id
  return siteId == null ? null : { siteId, locationId: requesterRow.value?.work_location_id ?? null }
})

type Step = 'list' | 'where' | 'pin' | 'name'
const step = ref<Step>(props.startAt)

// ---- The list ---------------------------------------------------------------

const query = ref('')
const searching = ref(false)
const searched = ref<{ text: string; result: LocationSearchResult } | null>(null)
const searchError = ref('')
const recents = ref(readRecentPlaces())

// A changed query is a new question: the last search's answer goes.
watch(query, (now) => {
  if (searched.value && now.trim() !== searched.value.text) searched.value = null
  searchError.value = ''
})

const declined = computed(() =>
  searched.value && searched.value.result.status === 'declined'
    ? declinedView(searched.value.result, t, { canPin: mapOn.value, locale: getDateConfig().defaultLocale })
    : null,
)

const groups = computed<PickerGroup[]>(() => {
  if (searched.value) {
    const out: PickerGroup[] = []
    const rows = candidateRows(searched.value.result, t)
    if (rows.length) out.push({ key: 'candidates', heading: t('place-picker-addresses'), rows })
    const actions: PickerRow[] = []
    // An address the packs don't hold can still be kept, as text.
    if (!rows.length && keepsTyped(props.accepts) && searched.value.result.reason !== 'postal_address') {
      actions.push({
        key: 'typed',
        name: t('place-picker-use-typed', { query: searched.value.text }),
        action: 'typed',
        choice: typedChoice(searched.value.text),
      })
    }
    if (mapOn.value) actions.push(pinRow(t))
    if (actions.length) out.push({ key: 'actions', rows: actions })
    return out
  }
  if (query.value.trim()) {
    return findGroups(
      {
        query: query.value,
        sites: sites.value,
        locations: locations.value,
        canSearch: mapOn.value,
        canPin: mapOn.value,
        canType: keepsTyped(props.accepts),
        clientName: clientName.value,
      },
      t,
    )
  }
  return suggestionGroups(
    {
      accepts: props.accepts,
      requester: props.requester,
      addresses: addresses.value,
      workSite: workSite.value,
      client: props.client,
      clientName: clientName.value,
      sites: sites.value,
      locations: locations.value,
      recents: offersSites(props.accepts) ? recents.value : [],
      nearSiteId: props.nearSiteId,
      canPin: mapOn.value,
      nameable: props.nameable !== null,
    },
    t,
  )
})

/** What Find says it finds. */
const findLabel = computed(() => {
  if (props.accepts === 'address') return mapOn.value ? t('place-picker-find-address') : t('place-picker-type-address')
  return mapOn.value ? t('place-picker-find') : t('place-picker-find-names')
})

/** Nothing to pick from and nothing typed: say how places come to be. */
const empty = computed(() => !query.value.trim() && groups.value.every((g) => g.rows.length === 0))

/** Candidates put the precision under the address at every width: an
 *  address is too long to share a line with it. */
const stacked = computed(() => props.phone || !!searched.value)

async function runSearch(country?: string): Promise<void> {
  const text = query.value.trim()
  if (!text || !mapOn.value || searching.value) return
  searching.value = true
  searchError.value = ''
  try {
    const result = await locationService.search(text, country ?? readSearchCountry())
    if (country && result.status === 'found') rememberSearchCountry(country)
    searched.value = { text, result }
  } catch (e) {
    searchError.value = extractErrorMessage(e, t('place-picker-search-failed'))
  } finally {
    searching.value = false
  }
}

// ---- Where at a site --------------------------------------------------------

const whereSite = ref<SiteRow | null>(null)
const whereLocationId = ref<number | null>(null)
const where = computed(() =>
  whereSite.value ? whereRows(whereSite.value, locations.value, whereLocationId.value, t) : [],
)

// ---- A dropped pin ----------------------------------------------------------

const map = ref<InstanceType<typeof LocationMap> | null>(null)
const start = computed(() => pinStart(props.current, addresses.value, poolSites.value))
const point = ref<LatLon | null>(start.value)
/** Offered on a phone that can say where it is. The position goes nowhere
 *  but the map: it isn't kept, and it's sent only as the pin the person
 *  confirms. */
const whereIAm = useWhereIAm(
  () => props.phone,
  (at) => map.value?.setView(at, 17),
)
const canLocate = whereIAm.available
const locating = whereIAm.locating
const locateError = computed(() => (whereIAm.failed.value ? t('place-picker-locate-failed') : ''))
const useWhereIAmNow = whereIAm.locate

// ---- A name -----------------------------------------------------------------

const naming = ref<Exclude<PlaceChoice, SiteChoice> | null>(null)
/** The name step was reached from the list's own "Name this place". */
const namingOwn = ref(false)
const name = ref('')
/** Whose the new site is: the requester's client, unless changed. */
const nameClient = ref<number | null>(null)
const saving = ref(false)
const nameError = ref('')

async function saveNamed(): Promise<void> {
  const choice = naming.value
  if (!choice || !name.value.trim() || saving.value) return
  saving.value = true
  nameError.value = ''
  try {
    const { body, pinAfter } = siteFromChoice(choice, name.value)
    if (clients.shown.value && nameClient.value != null) body.client_id = nameClient.value
    let site = await placesService.createSite(body)
    if (pinAfter) site = await placesService.setSitePin(site.id, pinAfter.latitude, pinAfter.longitude)
    void cache.invalidateQueries({ key: PLACES_SITE_LIST_KEY })
    finish(siteChoice(site, null, locations.value))
  } catch (e) {
    nameError.value = extractErrorMessage(e, t('place-picker-name-failed'))
  } finally {
    saving.value = false
  }
}

// ---- Choosing ---------------------------------------------------------------

function finish(choice: PlaceChoice): void {
  if (needsName(choice, props.accepts) && choice.kind !== 'site') {
    askName(choice, false)
    return
  }
  if (choice.kind === 'site') rememberPlace(choice.siteId, choice.locationId)
  emit('choose', choice)
}

function askName(choice: Exclude<PlaceChoice, SiteChoice>, own: boolean): void {
  naming.value = choice
  namingOwn.value = own
  name.value = ''
  nameClient.value = props.client?.id ?? null
  nameError.value = ''
  step.value = 'name'
}

function pick(row: PickerRow): void {
  if (row.action === 'name') {
    if (props.nameable) askName(props.nameable, true)
    return
  }
  if (row.action === 'search') {
    void runSearch()
    return
  }
  if (row.action === 'pin') {
    point.value = start.value
    whereIAm.reset()
    step.value = 'pin'
    return
  }
  const choice = row.choice
  if (!choice) return
  // A site with locations inside asks where; one more tap confirms, and a
  // location is never forced.
  if (choice.kind === 'site' && choice.locationId == null && step.value === 'list') {
    const site = sites.value.find((s) => s.id === choice.siteId)
    if (site && whereRows(site, locations.value, null, t).length > 0) {
      whereSite.value = site
      whereLocationId.value = null
      step.value = 'where'
      return
    }
  }
  finish(choice)
}

function confirm(): void {
  if (step.value === 'where' && whereSite.value) {
    finish(siteChoice(whereSite.value, whereLocationId.value, locations.value))
  } else if (step.value === 'pin' && point.value) {
    finish({
      kind: 'pin',
      latitude: point.value.lat,
      longitude: point.value.lon,
      label: t('place-picker-dropped-pin'),
    })
  } else if (step.value === 'name') {
    void saveNamed()
  }
}

function back(): void {
  if (step.value === 'list' || (step.value === 'pin' && props.startAt === 'pin')) emit('close')
  else if (step.value === 'name' && naming.value?.kind === 'pin' && !namingOwn.value) step.value = 'pin'
  else step.value = 'list'
}

const confirmLabel = computed(() => {
  if (step.value === 'where') return t('place-picker-use-place')
  if (step.value === 'pin') return t('places-pin-use')
  return step.value === 'name' ? t('place-picker-name-save') : null
})
const confirmDisabled = computed(
  () => (step.value === 'pin' && !point.value) || (step.value === 'name' && !name.value.trim()),
)
const title = computed(() => {
  if (step.value === 'pin') return t('place-picker-pin-title')
  if (step.value === 'name') return t('place-picker-name-title')
  return t('place-picker-title')
})
/** What the back control says: the page behind on the list, else "Place". */
const backText = computed(() =>
  step.value === 'list' || (step.value === 'pin' && props.startAt === 'pin')
    ? props.backLabel || t('place-picker-back')
    : t('place-picker-title'),
)

// ---- Keys -------------------------------------------------------------------

const root = ref<HTMLElement | null>(null)

/** Up and down walk the field and the rows; the field keeps typing. */
function onKeydown(event: KeyboardEvent): void {
  if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return
  const stops = Array.from(root.value?.querySelectorAll<HTMLElement>('[data-picker-stop]') ?? [])
  if (stops.length === 0) return
  const at = stops.indexOf(document.activeElement as HTMLElement)
  const next = event.key === 'ArrowDown' ? Math.min(stops.length - 1, at + 1) : Math.max(0, at - 1)
  event.preventDefault()
  stops[next]?.focus()
}

function onEnter(): void {
  const text = query.value.trim()
  if (!text) return
  if (mapOn.value && !searched.value) {
    void runSearch()
    return
  }
  // With search off, Enter takes the only match.
  const rows = groups.value.flatMap((g) => g.rows).filter((r) => r.choice && !r.action)
  if (rows.length === 1) pick(rows[0])
}

watch(step, async () => {
  await nextTick()
  root.value?.querySelector<HTMLElement>('[data-picker-focus]')?.focus()
})
</script>

<template>
  <div ref="root" class="flex min-h-0 flex-1 flex-col" data-testid="place-picker" :data-step="step" @keydown="onKeydown">
    <!-- A phone's app bar: the way back, the step, and the step's one
         filled button. -->
    <header
      v-if="phone"
      class="grid shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-2 border-b border-default bg-surface px-2 pt-[env(safe-area-inset-top)]"
    >
      <button
        type="button"
        class="flex min-h-11 min-w-0 items-center gap-0.5 justify-self-start rounded px-1 text-base text-accent"
        data-testid="place-picker-back"
        @click="back"
      >
        <Icon name="chevronLeft" size="md" />
        <span class="truncate">{{ backText }}</span>
      </button>
      <h2 class="text-base font-semibold text-primary">{{ title }}</h2>
      <span class="flex min-h-11 items-center justify-self-end pr-2">
        <Button v-if="confirmLabel" size="sm" :loading="saving" :disabled="confirmDisabled" data-testid="place-picker-confirm" @click="confirm">
          {{ confirmLabel }}
        </Button>
      </span>
    </header>

    <!-- On desktop a step past the list says where back goes, and holds the
         step's button on the same line. -->
    <header v-else-if="step !== 'list'" class="flex shrink-0 items-center justify-between gap-2 border-b border-default px-3 py-2">
      <button
        type="button"
        class="flex items-center gap-1 rounded text-sm text-secondary hover:text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        data-testid="place-picker-back"
        @click="back"
      >
        <Icon name="chevronLeft" size="xs" />
        {{ step === 'pin' && startAt === 'pin' ? $t('common-cancel') : $t('place-picker-title') }}
      </button>
      <Button v-if="confirmLabel && step !== 'pin'" size="sm" :loading="saving" :disabled="confirmDisabled" data-testid="place-picker-confirm" @click="confirm">
        {{ confirmLabel }}
      </Button>
    </header>

    <!-- A dropped pin: the pin stays at the centre and the map moves under
         it, so a thumb never covers the spot. -->
    <div v-if="step === 'pin'" class="flex min-h-0 flex-1 flex-col">
      <div :class="phone ? 'min-h-0 flex-1' : 'h-72 shrink-0'">
        <LocationMap
          v-if="tileSource"
          ref="map"
          center-pin
          :center="start ? { lat: start.lat, lon: start.lon } : null"
          :zoom="start?.zoom ?? 4"
          :tile-source="tileSource"
          :cooperative="false"
          :fallback-foot="false"
          :label="$t('place-picker-pin-hint')"
          @center="point = $event"
        />
      </div>
      <!-- The hint, then what is true of a pin set by hand, with the
           step's other action on that line. -->
      <div
        class="flex shrink-0 flex-col border-t border-default bg-surface"
        :class="phone ? 'px-4 pt-3 pb-[calc(0.25rem+env(safe-area-inset-bottom))]' : 'px-3 py-2.5'"
      >
        <p class="text-primary" :class="phone ? 'text-base' : 'text-sm'">{{ $t('place-picker-pin-hint') }}</p>
        <div class="flex items-center justify-between gap-3">
          <p class="min-w-0 text-secondary" :class="phone ? 'text-sm' : 'text-xs'" :role="locateError ? 'status' : undefined">
            {{ locateError || $t('place-picker-pin-exact') }}
          </p>
          <button
            v-if="canLocate"
            type="button"
            class="min-h-11 shrink-0 text-base"
            :class="TEXT_ACTION"
            :disabled="locating"
            data-testid="place-picker-locate"
            @click="useWhereIAmNow"
          >
            {{ $t('place-picker-use-where-i-am') }}
          </button>
          <Button v-else-if="!phone" size="sm" :disabled="confirmDisabled" data-testid="place-picker-confirm" @click="confirm">
            {{ confirmLabel }}
          </Button>
        </div>
      </div>
    </div>

    <!-- A name: what makes an address a site, so it can be picked again. -->
    <form v-else-if="step === 'name'" class="flex flex-col" :class="phone ? 'gap-3 p-4' : 'gap-2.5 p-3'" @submit.prevent="confirm">
      <p v-if="naming" class="text-secondary [overflow-wrap:anywhere]" :class="phone ? 'text-base' : 'text-sm'">{{ naming.label }}</p>
      <FormInput
        v-model="name"
        :label="$t('place-picker-name-label')"
        :placeholder="$t('place-picker-name-placeholder')"
        :description="accepts === 'site' ? $t('place-picker-name-why-site') : $t('place-picker-name-why')"
        :error="nameError"
        :size="phone ? 'md' : 'sm'"
        maxlength="120"
        data-picker-focus
      />
      <ClientPicker
        v-if="clients.shown.value"
        v-model="nameClient"
        :label="$t('places-site-client')"
        :none-label="$t('places-our-places')"
        :size="phone ? 'md' : 'sm'"
        data-testid="place-picker-name-client"
      />
    </form>

    <!-- Where at a site: anywhere first, and chosen. -->
    <div v-else-if="step === 'where' && whereSite" class="flex min-h-0 flex-1 flex-col overflow-y-auto" :class="phone ? 'gap-1 p-4' : 'gap-1 p-3'">
      <h3 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('place-picker-where-at', { site: whereSite.name }) }}</h3>
      <ul class="-mx-2 flex flex-col" role="listbox" :aria-label="$t('place-picker-where-at', { site: whereSite.name })">
        <li v-for="(row, i) in where" :key="row.key" role="presentation">
          <button
            type="button"
            role="option"
            class="flex w-full items-center gap-2 rounded-md text-left hover:bg-surface-hover focus-visible:bg-surface-hover focus-visible:outline-none"
            :class="[phone ? 'min-h-11 py-1.5 text-base' : 'py-1.5 text-sm', row.chosen ? 'font-medium text-primary' : 'text-primary']"
            :style="{ paddingInlineStart: `${0.5 + (row.level ?? 0)}rem`, paddingInlineEnd: '0.5rem' }"
            :aria-selected="!!row.chosen"
            data-picker-stop
            :data-picker-focus="i === 0 ? '' : undefined"
            @click="whereLocationId = row.choice?.kind === 'site' ? row.choice.locationId : null"
            @dblclick="confirm"
          >
            <span class="min-w-0 flex-1 [overflow-wrap:anywhere]">{{ row.name }}</span>
            <Icon v-if="row.chosen" name="check" size="sm" class="shrink-0 text-accent" />
          </button>
        </li>
      </ul>
    </div>

    <!-- The list: suggestions, names as someone types, or what a search found. -->
    <div v-else class="flex min-h-0 flex-1 flex-col overflow-y-auto" :class="phone ? 'gap-2 p-4' : 'gap-1.5 p-3'">
      <FormInput
        v-model="query"
        type="search"
        :placeholder="findLabel"
        :aria-label="findLabel"
        :size="phone ? 'md' : 'sm'"
        enterkeyhint="search"
        autocomplete="off"
        data-picker-stop
        data-picker-focus
        data-testid="place-picker-find"
        @keydown.enter.prevent="onEnter"
      />

      <p v-if="searching" class="pt-2 text-secondary" :class="phone ? 'text-base' : 'text-sm'" role="status">{{ $t('place-picker-searching') }}</p>
      <p v-else-if="searchError" class="pt-2 text-status-error" :class="phone ? 'text-base' : 'text-sm'" role="alert">{{ searchError }}</p>

      <div v-if="declined" class="flex flex-col gap-1.5 pt-2" role="status" data-testid="place-picker-declined">
        <p class="text-primary" :class="phone ? 'text-base' : 'text-sm'">{{ declined.message }}</p>
        <div v-if="declined.countries.length" class="flex flex-wrap gap-x-4 gap-y-1">
          <button
            v-for="code in declined.countries"
            :key="code"
            type="button"
            :class="[TEXT_ACTION, phone ? 'min-h-11 text-base' : 'text-sm']"
            data-picker-stop
            @click="runSearch(code)"
          >
            {{ $t('place-picker-search-in', { country: countryName(code, getDateConfig().defaultLocale) }) }}
          </button>
        </div>
      </div>

      <p v-if="empty" class="pt-2 text-secondary" :class="phone ? 'text-base' : 'text-sm'">
        {{ accepts === 'site' ? $t('place-picker-empty-sites') : accepts === 'address' ? $t('place-picker-empty-address') : $t('place-picker-empty') }}
      </p>

      <div
        v-for="(g, gi) in groups"
        :key="g.key"
        class="flex flex-col"
        :class="g.heading ? 'pt-2' : gi > 0 ? 'border-t border-default pt-1.5' : 'pt-1'"
      >
        <h3 v-if="g.heading" class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ g.heading }}</h3>
        <ul v-if="g.rows.length" class="-mx-2 flex flex-col">
          <li v-for="row in g.rows" :key="row.key">
            <button
              type="button"
              class="flex w-full rounded-md px-2 text-left hover:bg-surface-hover focus-visible:bg-surface-hover focus-visible:outline-none"
              :class="[
                stacked ? 'flex-col justify-center' : 'items-baseline gap-3',
                phone ? 'min-h-11 py-1.5' : 'py-1.5',
              ]"
              data-picker-stop
              :data-testid="row.action ? `place-picker-${row.action}` : 'place-picker-row'"
              @click="pick(row)"
            >
              <span
                :class="[
                  phone ? 'text-base' : 'text-sm',
                  row.action ? 'font-medium text-accent' : 'text-primary',
                  stacked || !row.detail ? 'min-w-0 [overflow-wrap:anywhere]' : 'max-w-[60%] min-w-28 shrink-0 truncate',
                ]"
              >{{ row.name }}</span>
              <span
                v-if="row.detail"
                class="min-w-0 text-secondary"
                :class="phone ? 'text-sm [overflow-wrap:anywhere]' : stacked ? 'text-xs' : 'truncate text-sm'"
              >{{ row.detail }}</span>
            </button>
          </li>
        </ul>
        <p v-if="g.foot" class="text-secondary" :class="[phone ? 'text-sm' : 'text-xs', g.rows.length ? 'pt-1' : 'pt-2']">{{ g.foot }}</p>
      </div>

      <!-- About the place the job already has, so it stays below the ways
           to choose another, and goes once one is being looked for. -->
      <div v-if="home !== null && !query.trim()" class="mt-1 border-t border-default pt-3" data-testid="place-picker-home">
        <ToggleSwitch
          :model-value="home"
          :label="$t('ticket-place-home')"
          :description="$t('ticket-place-home-hint')"
          size="sm"
          @update:model-value="emit('mark', $event)"
        />
      </div>
    </div>
  </div>
</template>
