<!--
Where an asset is (02-experience.md 7.1 and 7.3): the Place row of the
asset's details, in place of the free-text Location.

One line when the asset is where it lives. When it is away, a sentence says
so and since when, then "Now at" and "Usually" on two rows that share a
label column. A live stand-in is the same sentence turned to face this
asset: what is standing in for it, or what it is standing in for.

The text someone typed as its location stays underneath as a note while it
says something the place doesn't (the `note` slot, which the page fills
with the field it always had), so nothing typed is lost and imports keep
working.

Staff only: the page keeps the plain Location row for anyone else.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { assetPlaceKeys, assetPlaceService } from '@nosdesk/core/services/assetPlaceService'
import { assetStandinService } from '@nosdesk/core/services/assetStandinService'
import type { AssetPlaceView, AssetWhereabouts } from '@nosdesk/core/types/asset'
import type { SiteRow } from '@nosdesk/core/types/places'
import Modal from '@/components/Modal.vue'
import Button from '@/components/common/Button.vue'
import Checkbox from '@/components/common/Checkbox.vue'
import PlacePath from '@/components/places/PlacePath.vue'
import { mapsHrefOf } from '@/components/places/placeBrief'
import { TEXT_ACTION } from '@/components/places/styles'
import { useSyncActions } from '@/composables/useSyncActions'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { openExternalUrl } from '@/platform'
import { extractErrorMessage } from '@/utils/errors'
import AssetMoveModal from './AssetMoveModal.vue'
import { dayOf, formatDay } from './assetTimeline'

const props = withDefaults(
  defineProps<{
    assetId: number
    assetName: string
    status?: string | null
    onLoan?: boolean
    /** The location someone typed, kept as a note. */
    locationText?: string | null
    /** Staff may move it and end a stand-in. */
    canMove?: boolean
    /** Whose it is, so its first move can offer the site's client. */
    clientId?: number | null
  }>(),
  { status: null, onLoan: false, locationText: null, canMove: false, clientId: null },
)

const emit = defineEmits<{ changed: [] }>()

const { $t } = useFluent()
const t = (key: string, args?: Record<string, string | number>) => $t(key, args)
const cache = useWorkspaceQueryCache()

const query = useWorkspaceQuery({
  key: () => assetPlaceKeys.forAsset(props.assetId),
  query: () => assetPlaceService.whereabouts(props.assetId),
})
const where = computed<AssetWhereabouts | null>(() => query.data.value ?? null)

function refresh(): void {
  void cache.invalidateQueries({ key: assetPlaceKeys.forAsset(props.assetId) })
}

useSyncActions(
  (actions) => {
    const id = props.assetId
    const mine = actions.some((a) => {
      const d = a.data as { asset_id?: number; original_asset_id?: number; standin_asset_id?: number | null }
      return d.asset_id === id || d.original_asset_id === id || d.standin_asset_id === id
    })
    if (mine) refresh()
  },
  { aggregates: ['asset_move', 'asset_standin'], debounceMs: 250 },
)

const sites = useAggregate<SiteRow>('site')

const current = computed(() => where.value?.current ?? null)
const usual = computed(() => where.value?.usual ?? null)
const away = computed(() => !!where.value?.away)

function pathOf(place: AssetPlaceView) {
  return {
    parts: place.label.split(' › ').map((name) => ({ name })),
    to: place.location_id == null ? `/places/${place.site_id}` : `/places/${place.site_id}/${place.location_id}`,
  }
}

/** The site's address and maps link, from the pool. A home's address isn't
 *  there, so it has neither here; its page has both. */
const site = computed(() => (current.value ? (sites.value.find((s) => s.id === current.value!.site_id) ?? null) : null))
const address = computed(() => site.value?.address ?? null)
const maps = computed(() => (site.value ? mapsHrefOf(site.value, site.value.address) : null))

const since = computed(() => (where.value?.since ? formatDay(dayOf(where.value.since), 'monthDay') : null))

/** The live stand-in, as one sentence facing this asset. */
const standin = computed(() => {
  const s = where.value?.standin
  if (!s) return null
  const other =
    s.role === 'standin'
      ? { name: s.original.name ?? `#${s.original.id}`, to: `/assets/${s.original.id}` }
      : { name: s.standin?.name ?? s.standin_label ?? t('asset-standin-something'), to: s.standin ? `/assets/${s.standin.id}` : null }
  return {
    id: s.id,
    role: s.role ?? 'original',
    other,
    described: s.described,
    originalName: s.original.name ?? props.assetName,
    standinName: s.standin?.name ?? s.standin_label ?? t('asset-standin-something'),
  }
})

const sentence = computed(() => {
  if (!away.value) return null
  return since.value ? t('asset-place-away-since', { date: since.value }) : t('asset-place-away')
})

/** The typed text is worth showing while it says something the place
 *  doesn't; with no place it is all there is. */
const showNote = computed(() => {
  const text = props.locationText?.trim()
  if (!current.value) return true
  return !!text && text !== current.value.label && text !== current.value.label.split(' › ').at(-1)
})

function openMaps(): void {
  if (maps.value) void openExternalUrl(maps.value)
}

// ---- Move -------------------------------------------------------------------

const moveOpen = ref(false)

function onMoved(): void {
  refresh()
  emit('changed')
}

// ---- End the stand-in -------------------------------------------------------

const endOpen = ref(false)
const returnOriginal = ref(true)
const returnStandin = ref(true)
const ending = ref(false)
const endError = ref('')

/** The other asset of the swap, read when the dialog opens: whether each
 *  one has a usual place to go back to decides which lines are offered. */
const otherId = computed(() => {
  const s = where.value?.standin
  if (!s) return null
  return s.role === 'standin' ? s.original.id : (s.standin?.id ?? null)
})
const otherQuery = useWorkspaceQuery({
  key: () => assetPlaceKeys.forAsset(otherId.value ?? 0),
  query: () => assetPlaceService.whereabouts(otherId.value!).catch(() => null),
  enabled: () => endOpen.value && otherId.value != null,
})
const otherUsual = computed(() => otherQuery.data.value?.usual ?? null)
/** A line is offered only for an asset that has a usual place: with none,
 *  it stays where it is either way. */
const offersReturnOriginal = computed(() => !!(standin.value?.role === 'standin' ? otherUsual.value : usual.value))
const offersReturnStandin = computed(
  () => !!standin.value && !standin.value.described && !!(standin.value.role === 'standin' ? usual.value : otherUsual.value),
)

function askEnd(): void {
  returnOriginal.value = true
  returnStandin.value = true
  endError.value = ''
  endOpen.value = true
}

async function endStandin(): Promise<void> {
  const s = standin.value
  if (!s || ending.value) return
  ending.value = true
  endError.value = ''
  try {
    await assetStandinService.end(s.id, {
      return_original: returnOriginal.value && offersReturnOriginal.value,
      // A described item has nowhere of its own to go back to.
      ...(s.described ? {} : { return_standin: returnStandin.value && offersReturnStandin.value }),
    })
    endOpen.value = false
    refresh()
    emit('changed')
  } catch (e) {
    endError.value = extractErrorMessage(e, t('asset-standin-end-failed'))
  } finally {
    ending.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-1" data-testid="asset-place" :data-state="!current ? 'none' : away ? 'away' : 'home'">
    <div class="flex items-baseline justify-between gap-3">
      <h3 class="text-xs font-medium text-tertiary">{{ $t('asset-place-heading') }}</h3>
      <button
        v-if="canMove"
        type="button"
        class="text-sm max-md:-my-2.5 max-md:min-h-11"
        :class="TEXT_ACTION"
        data-testid="asset-place-move"
        @click="moveOpen = true"
      >
        {{ current ? $t('asset-place-move') : $t('asset-place-set') }}
      </button>
    </div>

    <!-- Where it lives, and it is there: one line, then the address. -->
    <template v-if="current && !away">
      <p class="text-sm font-medium [overflow-wrap:anywhere]">
        <RouterLink :to="pathOf(current).to" class="hover:underline"><PlacePath :parts="pathOf(current).parts" /></RouterLink>
      </p>
      <p v-if="address || maps" class="flex flex-wrap items-baseline gap-x-4 gap-y-0.5 text-sm text-secondary">
        <span v-if="address" class="[overflow-wrap:anywhere]">{{ address }}</span>
        <a v-if="maps" :href="maps" :class="TEXT_ACTION" target="_blank" rel="noopener noreferrer" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</a>
      </p>
    </template>

    <!-- Away: the sentence, then the two places on one label column. -->
    <template v-else-if="current">
      <p class="text-sm font-medium text-primary" data-testid="asset-place-away">{{ sentence }}</p>
      <dl class="flex flex-col gap-0.5 text-sm">
        <div class="flex items-baseline gap-3">
          <dt class="w-16 shrink-0 text-secondary">{{ $t('asset-place-now-at') }}</dt>
          <dd class="min-w-0 flex-1 [overflow-wrap:anywhere]">
            <RouterLink :to="pathOf(current).to" class="hover:underline"><PlacePath :parts="pathOf(current).parts" /></RouterLink>
          </dd>
        </div>
        <div v-if="usual" class="flex items-baseline gap-3">
          <dt class="w-16 shrink-0 text-secondary">{{ $t('asset-place-usually') }}</dt>
          <dd class="min-w-0 flex-1 [overflow-wrap:anywhere]">
            <RouterLink :to="pathOf(usual).to" class="hover:underline"><PlacePath :parts="pathOf(usual).parts" /></RouterLink>
          </dd>
        </div>
      </dl>
    </template>

    <p v-else-if="where" class="text-sm text-secondary">{{ $t('asset-place-none') }}</p>

    <!-- The stand-in, turned to face this asset. -->
    <p v-if="standin" class="text-sm text-primary" data-testid="asset-place-standin">
      <span class="[overflow-wrap:anywhere]">
        <template v-if="standin.role === 'standin'">
          {{ $t('asset-place-standing-in-for') }}
          <RouterLink v-if="standin.other.to" :to="standin.other.to" class="font-medium hover:underline">{{ standin.other.name }}</RouterLink>
        </template>
        <template v-else>
          <RouterLink v-if="standin.other.to" :to="standin.other.to" class="font-medium hover:underline">{{ standin.other.name }}</RouterLink>
          <span v-else class="font-medium">{{ standin.other.name }}</span>
          {{ $t('asset-place-is-standing-in') }}
        </template>
      </span>
    </p>

    <!-- What can be done from here, said in words on one line. At home,
         Open in Maps sits beside the address instead. -->
    <p v-if="(away && maps) || (standin && canMove)" class="flex flex-wrap items-baseline gap-x-5 text-sm">
      <a v-if="away && maps" :href="maps" :class="[TEXT_ACTION, 'max-md:flex max-md:min-h-11 max-md:items-center']" target="_blank" rel="noopener noreferrer" @click.prevent="openMaps">{{ $t('location-map-open-in-maps') }}</a>
      <button v-if="standin && canMove" type="button" :class="[TEXT_ACTION, 'max-md:min-h-11']" data-testid="asset-place-end-standin" @click="askEnd">
        {{ $t('asset-standin-end') }}
      </button>
    </p>

    <!-- What someone typed as its location, while it adds something. -->
    <div v-if="showNote && where" class="flex flex-col gap-0.5 pt-1" data-testid="asset-place-note">
      <span v-if="current" class="text-xs text-tertiary">{{ $t('asset-place-note') }}</span>
      <slot name="note" />
    </div>

    <AssetMoveModal
      v-if="canMove"
      :show="moveOpen"
      :asset-id="assetId"
      :asset-name="assetName"
      :status="status"
      :on-loan="onLoan"
      :near-site-id="current?.site_id ?? null"
      :client-id="clientId"
      :first-move="where != null && !current"
      @close="moveOpen = false"
      @moved="onMoved"
    />

    <Modal v-if="standin && canMove" :show="endOpen" :title="$t('asset-standin-end-title')" size="sm" @close="endOpen = false">
      <div class="flex flex-col gap-3" data-testid="asset-standin-end">
        <div v-if="offersReturnOriginal" class="flex items-center max-md:min-h-11">
          <Checkbox v-model="returnOriginal" :label="$t('asset-standin-end-return-original', { asset: standin.originalName })" />
        </div>
        <div v-if="offersReturnStandin" class="flex items-center max-md:min-h-11">
          <Checkbox v-model="returnStandin" :label="$t('asset-standin-end-return-standin', { standin: standin.standinName })" />
        </div>
        <p v-if="offersReturnOriginal || offersReturnStandin" class="text-xs text-secondary max-md:text-sm">{{ $t('asset-standin-end-hint') }}</p>
        <p v-else class="text-sm text-secondary">{{ $t('asset-standin-end-nothing-to-return') }}</p>
        <p v-if="endError" class="text-sm text-status-error" role="alert">{{ endError }}</p>
      </div>
      <template #footer>
        <div class="modal-actions">
          <Button variant="secondary" @click="endOpen = false">{{ $t('common-cancel') }}</Button>
          <Button :loading="ending" data-testid="asset-standin-end-submit" @click="endStandin">{{ $t('asset-standin-end') }}</Button>
        </div>
      </template>
    </Modal>
  </div>
</template>
