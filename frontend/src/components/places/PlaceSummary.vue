<!--
A chosen place in small: in the Places pane on desktop and in the sheet on
a phone. The site page's reading order: where it is, how to get in, what is
here now, what is inside.

It paints at once from what the tree already knows (the name, the address)
and fills in from the place's brief, which Pinia Colada keeps between
visits. A job reads the same way, through the ticket's own brief. A job whose
place is only suggested has no brief: it shows what the list knows, says
"Suggested", and its ticket is where the place gets saved.
-->
<script setup lang="ts">
import { computed } from 'vue'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import type { PlaceBrief } from '@nosdesk/core/types/places'
import { ticketRoute } from '@nosdesk/core/utils/ticketRoutes'
import LinkButton from '@/components/common/LinkButton.vue'
import { openExternalUrl } from '@/platform'
import PlaceTree from './PlaceTree.vue'
import { approximateWords, mapsHref } from './placeBrief'
import { parseKey, type PlaceTreeRow, type Translate } from './placesModel'
import { TEXT_ACTION } from './styles'

const props = defineProps<{
  /** The chosen row's key: a site, a location or a job. */
  subject: string
  /** What the list already shows, until the brief arrives. */
  name: string
  address?: string | null
  /** False when the geocoder matched a neighbouring suburb. */
  placeConfirmed?: boolean | null
  /** The locations inside, for a site or a location. */
  inside?: PlaceTreeRow[]
  /** A job whose place is only suggested: its ticket, and the maps link. */
  suggested?: { number: number; title: string; maps: string | null }
  phone?: boolean
  canEdit?: boolean
  /** The map is on, so a pin can be set or moved. */
  mapOn?: boolean
}>()

const emit = defineEmits<{ select: [id: string]; 'move-pin': [] }>()

const { $t } = useFluent()
const t = $t as Translate

const parsed = computed(() => parseKey(props.subject))

const briefQuery = useWorkspaceQuery({
  key: () => {
    const p = parsed.value
    if (!p) return ['places', 'none']
    if (p.kind === 'site') return placesKeys.siteBrief(p.id)
    return p.kind === 'loc' ? placesKeys.locationBrief(p.id) : placesKeys.ticketPlaceBrief(p.id)
  },
  query: (): Promise<PlaceBrief> => {
    const p = parsed.value!
    if (p.kind === 'site') return placesService.siteBrief(p.id)
    return p.kind === 'loc' ? placesService.locationBrief(p.id) : placesService.ticketPlaceBrief(p.id)
  },
  enabled: () => parsed.value !== null && !props.suggested,
})
const brief = computed(() => briefQuery.data.value ?? null)

const isJob = computed(() => parsed.value?.kind === 'job')
const ticket = computed(() => props.suggested ?? brief.value?.identity.ticket ?? null)
const title = computed(() => {
  if (props.suggested) return props.name
  if (!isJob.value) return brief.value?.identity.location?.name ?? brief.value?.identity.site?.name ?? props.name
  return brief.value?.identity.label ?? brief.value?.where.address ?? props.address ?? t('places-job-address')
})
/** The address line. A job at an unnamed address has it as its title. */
const addressLine = computed(() => {
  const address = brief.value?.where.address ?? props.address ?? null
  if (isJob.value && !props.suggested && !brief.value?.identity.label) return null
  return address
})
const noAddress = computed(() => !!brief.value && !isJob.value && brief.value.gaps.includes('no_address'))
const approximate = computed(() => approximateWords(brief.value?.where, t, props.placeConfirmed))
const maps = computed(() => (props.suggested ? props.suggested.maps : mapsHref(brief.value)))
const pagePath = computed(() => brief.value?.hand_off.place_page ?? null)
const notes = computed(() => brief.value?.getting_in.notes ?? [])
const archived = computed(() => brief.value?.gaps.includes('archived') ?? false)
const hasPin = computed(() => brief.value != null && brief.value.where.latitude != null)

const hereNow = computed(() => {
  const counts = brief.value?.here_now.counts
  if (!counts) return []
  const lines: { key: string; text: string; anchor: string }[] = []
  if (counts.assets) lines.push({ key: 'assets', text: t('places-count-assets', { count: counts.assets }), anchor: 'place-assets' })
  if (counts.open_tickets) {
    lines.push({
      key: 'tickets',
      text: t(isJob.value ? 'places-count-other-jobs' : 'places-count-open-tickets', { count: counts.open_tickets }),
      anchor: 'place-tickets',
    })
  }
  if (counts.standins) lines.push({ key: 'standins', text: t('places-count-standins', { count: counts.standins }), anchor: 'place-standins' })
  return lines
})
const otherJobs = computed(() => (isJob.value ? (brief.value?.here_now.open_tickets ?? []) : []))

function openMaps(): void {
  if (maps.value) void openExternalUrl(maps.value)
}
</script>

<template>
  <div class="flex flex-col" :class="phone ? 'gap-3' : 'gap-4'" data-testid="place-summary">
    <div class="flex flex-col gap-0.5">
      <RouterLink
        v-if="isJob && ticket?.number != null"
        :to="ticketRoute(ticket.number)"
        class="text-secondary hover:text-primary hover:underline"
        :class="phone ? 'text-sm' : 'text-xs'"
      ><span class="tabular-nums">#{{ ticket.number }}</span> {{ ticket.title }}</RouterLink>
      <h2 class="font-semibold text-primary [overflow-wrap:anywhere]" :class="phone ? 'text-lg' : 'text-base'">{{ title }}</h2>
      <p v-if="addressLine" class="text-secondary" :class="phone ? 'text-base' : 'text-sm'">{{ addressLine }}</p>
      <p v-else-if="noAddress" class="text-secondary" :class="phone ? 'text-base' : 'text-sm'">{{ $t('places-no-fixed-address') }}</p>
      <p v-if="suggested" class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'" data-testid="place-suggested">{{ $t('places-job-suggested') }}</p>
      <p v-if="approximate" class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'" data-testid="place-approximate">{{ approximate }}</p>
      <p v-if="archived" class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-archived') }}</p>
    </div>

    <!-- One filled button on a phone; text actions beside it, never a second row. -->
    <div class="flex flex-wrap items-center gap-x-5 gap-y-2" :class="phone ? 'text-base' : 'text-sm'">
      <template v-if="maps">
        <LinkButton v-if="phone" :href="maps" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</LinkButton>
        <a v-else :href="maps" :class="TEXT_ACTION" target="_blank" rel="noopener noreferrer" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</a>
      </template>
      <RouterLink v-if="pagePath" :to="pagePath" :class="TEXT_ACTION" data-testid="place-open-page">{{ $t('places-open-page') }}</RouterLink>
      <RouterLink v-if="isJob && ticket?.number != null" :to="ticketRoute(ticket.number)" :class="TEXT_ACTION">{{ $t('places-open-ticket') }}</RouterLink>
      <button v-if="canEdit && mapOn && !isJob && brief && !noAddress" type="button" :class="TEXT_ACTION" @click="emit('move-pin')">
        {{ hasPin ? $t('places-move-pin') : $t('places-set-pin') }}
      </button>
    </div>

    <div v-if="notes.length" class="flex flex-col gap-2">
      <div v-for="note in notes" :key="`${note.place}:${note.id}`" class="flex flex-col gap-0.5">
        <h3 v-if="notes.length > 1" class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ note.name }}</h3>
        <p class="whitespace-pre-line text-primary [overflow-wrap:anywhere]" :class="phone ? 'text-base' : 'text-sm'">{{ note.text }}</p>
      </div>
    </div>

    <div v-if="hereNow.length" class="flex flex-col gap-1">
      <h3 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-here-now') }}</h3>
      <p v-if="phone" class="text-base text-primary">{{ hereNow.map((l) => l.text).join(' · ') }}</p>
      <ul v-else class="flex flex-col gap-0.5 text-sm">
        <li v-for="line in hereNow" :key="line.key">
          <RouterLink v-if="pagePath && !isJob" :to="{ path: pagePath, hash: `#${line.anchor}` }" class="text-primary hover:underline">{{ line.text }}</RouterLink>
          <span v-else class="text-primary">{{ line.text }}</span>
        </li>
      </ul>
    </div>

    <div v-if="otherJobs.length" class="flex flex-col gap-1">
      <h3 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-jobs-here') }}</h3>
      <ul class="flex flex-col gap-0.5" :class="phone ? 'text-base' : 'text-sm'">
        <li v-for="job in otherJobs" :key="job.id" class="flex items-baseline gap-2">
          <span class="shrink-0 tabular-nums text-secondary">#{{ job.number }}</span>
          <RouterLink v-if="job.number != null" :to="ticketRoute(job.number)" class="min-w-0 truncate text-primary hover:underline">{{ job.title }}</RouterLink>
        </li>
      </ul>
    </div>

    <div v-if="inside?.length && !isJob" class="flex flex-col gap-1">
      <h3 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ $t('places-inside') }}</h3>
      <PlaceTree :rows="inside" :touch="phone" :label="$t('places-inside')" class="-mx-1" @select="emit('select', $event)" />
    </div>
  </div>
</template>
