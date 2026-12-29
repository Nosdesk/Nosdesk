<script setup lang="ts">
/**
 * Admin > Places: maps and address search for this workspace, and what the
 * server offers them with. Each row says what is set now.
 *
 * - This workspace: the map (the `maps` engine, on or off) and where Places
 *   sits (the `places` area, shown or tucked away), from the workspace's
 *   features, and the country a search with nothing else to go on runs in.
 *   No other page carries these two switches yet; the SLA page has its own.
 * - This server: whether maps can be drawn (`LOCATION_ENABLED`), where tiles
 *   come from and which archive, and the packs folder. Read only: these are
 *   the server's settings, read at startup. On a self-hosted server each row
 *   names its setting, as the way to change it.
 * - Address packs: each pack searched, with its country, data and licences.
 *   The credits page has their notices.
 * - Placed on the map: how far the map has placed people's addresses, sites
 *   and open jobs, and Search again for what the packs couldn't place.
 */
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import BackButton from '@/components/common/BackButton.vue'
import Button from '@/components/common/Button.vue'
import ConfirmModal from '@/components/common/ConfirmModal.vue'
import SectionCard from '@/components/common/SectionCard.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import { NOSDESK_PRIVACY_URL, isNosdeskTileHost, tileHost } from '@/components/location/mapCredits'
import { countryName } from '@/components/places/picker/pickerModel'
import { applyWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import {
  getTileArchiveVersion,
  getTileBase,
  instanceConfigResolvedRef,
  isHostedDeploymentRef,
  isLocationEnabled,
} from '@nosdesk/core/services/instanceConfig'
import {
  placesAdminService,
  type AdminPlaces,
  type PinCounts,
} from '@nosdesk/core/services/placesAdminService'
import {
  workspaceFeaturesService,
  type AdminWorkspaceFeatures,
  type WorkspaceFeatureState,
} from '@nosdesk/core/services/workspaceFeaturesService'
import { formatDateTime, getDateConfig } from '@nosdesk/core/utils/dateUtils'

const fluent = useFluent()
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args)

/** Shared with the SLA page's switch, so both read one copy. */
const FEATURES_KEY = ['workspace', 'features', 'admin'] as const
const PLACES_KEY = ['location', 'admin'] as const

const queryCache = useWorkspaceQueryCache()
const featuresQuery = useWorkspaceQuery({
  key: FEATURES_KEY,
  query: () => workspaceFeaturesService.getAdmin(),
})
const placesQuery = useWorkspaceQuery({
  key: PLACES_KEY,
  query: () => placesAdminService.getAdmin(),
})

const hosted = isHostedDeploymentRef
const locale = computed(() => getDateConfig().defaultLocale)

// ---- This server -------------------------------------------------------------

/** From the instance config, which the app has before this page opens. */
const server = computed(() => {
  void instanceConfigResolvedRef.value
  const base = getTileBase()
  return {
    enabled: isLocationEnabled(),
    base,
    host: base ? tileHost(base) : null,
    version: getTileArchiveVersion(),
    nosdesk: isNosdeskTileHost(base),
  }
})

const places = computed<AdminPlaces | null>(() => placesQuery.data.value ?? null)

const packsValue = computed(() => {
  const p = places.value
  if (!p || !p.location_enabled) return null
  switch (p.packs_folder) {
    case 'unset':
      return t('admin-places-packs-folder-unset')
    case 'unreadable':
      return t('admin-places-packs-folder-unreadable')
    default: {
      if (p.packs.length === 0) return t('admin-places-packs-none')
      const countries = new Set(p.packs.map((pack) => pack.country)).size
      return t('admin-places-packs-count', { packs: p.packs.length, countries })
    }
  }
})

// ---- This workspace ----------------------------------------------------------

const features = computed(() => featuresQuery.data.value?.features ?? [])
/** Absent while the server doesn't offer the map. */
const mapsFeature = computed(() => features.value.find((f) => f.key === 'maps'))
const placesFeature = computed(() => features.value.find((f) => f.key === 'places'))
const mapsOn = computed(() => mapsFeature.value?.state === 'shown')

const placesOptions = computed(() => [
  { value: 'shown' as WorkspaceFeatureState, label: t('admin-places-area-shown') },
  { value: 'tucked' as WorkspaceFeatureState, label: t('admin-places-area-tucked') },
])

const saving = ref(false)
const featureError = ref<string | null>(null)
/** The map state the admin asked for, waiting on the confirmation. */
const pendingMaps = ref<WorkspaceFeatureState | null>(null)

async function setFeature(key: 'maps' | 'places', state: WorkspaceFeatureState): Promise<void> {
  saving.value = true
  featureError.value = null
  try {
    const view: AdminWorkspaceFeatures = await workspaceFeaturesService.set(key, state)
    queryCache.setQueryData(FEATURES_KEY, view)
    // Chrome follows now; the next delta confirms it.
    applyWorkspaceFeatures(Object.fromEntries(view.features.map((f) => [f.key, f.state])))
    if (key === 'maps') await queryCache.invalidateQueries({ key: [...PLACES_KEY] })
  } catch {
    featureError.value = t('admin-places-feature-error')
  } finally {
    saving.value = false
  }
}

function askMaps(on: boolean): void {
  featureError.value = null
  pendingMaps.value = on ? 'shown' : 'off'
}

async function confirmMaps(): Promise<void> {
  const state = pendingMaps.value
  if (!state) return
  await setFeature('maps', state)
  pendingMaps.value = null
}

const mapsDescription = computed(() => {
  if (!mapsOn.value) return t('admin-places-map-off-desc')
  return server.value.host
    ? t('admin-places-map-on-desc', { host: server.value.host })
    : t('admin-places-map-on-no-tiles-desc')
})

const defaultCountry = computed(() => {
  const d = places.value?.default_country
  if (!d) return null
  return {
    name: countryName(d.code, locale.value),
    from: {
      regional: t('admin-places-country-from-regional'),
      locale: t('admin-places-country-from-locale'),
      only_country: t('admin-places-country-from-only'),
    }[d.from],
    covered: d.covered,
  }
})

// ---- Placed on the map -------------------------------------------------------

/** Counts in words, zeros left out. */
function countsLine(c: PinCounts): string {
  if (c.total === 0) return t('admin-places-backfill-none')
  const parts: string[] = []
  if (c.placed) parts.push(t('admin-places-backfill-placed', { count: c.placed }))
  if (c.waiting) parts.push(t('admin-places-backfill-waiting', { count: c.waiting }))
  if (c.not_found) parts.push(t('admin-places-backfill-not-found', { count: c.not_found }))
  return parts.join(' · ')
}

const backfill = computed(() => {
  const b = places.value?.backfill
  return b && b.maps_on ? b : null
})

const notFound = computed(() => {
  const b = backfill.value
  return b ? b.addresses.not_found + b.sites.not_found + b.open_tickets.not_found : 0
})

const walkLine = computed(() => {
  const b = backfill.value
  if (!b) return ''
  if (b.walking) return t('admin-places-backfill-walking')
  if (b.walked_at) return t('admin-places-backfill-walked', { at: formatDateTime(b.walked_at) })
  return t('admin-places-backfill-not-walked')
})

const retrying = ref(false)
const retried = ref<number | null>(null)
const retryError = ref<string | null>(null)

async function retry(): Promise<void> {
  retrying.value = true
  retryError.value = null
  try {
    const result = await placesAdminService.retryBackfill()
    queryCache.setQueryData(PLACES_KEY, result.places)
    retried.value = result.retried
  } catch {
    retryError.value = t('admin-places-retry-error')
  } finally {
    retrying.value = false
  }
}
</script>

<template>
  <div class="flex-1">
    <div class="mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-4 sm:px-6">
      <div class="flex flex-col gap-2">
        <BackButton fallback-route="/settings" :label="t('settings-sidebar-heading')" compact />
        <div class="flex flex-col gap-1">
          <h1 class="text-xl font-bold text-primary sm:text-2xl">{{ t('admin-places-title') }}</h1>
          <p class="text-sm text-secondary sm:text-base">{{ t('admin-places-description') }}</p>
        </div>
      </div>

      <!-- This workspace: its own switches. -->
      <SectionCard content-padding="" data-setting-anchor="places-workspace">
        <template #title>{{ t('admin-places-workspace-heading') }}</template>
        <div class="flex flex-col divide-y divide-subtle">
          <div class="px-4 py-2" data-testid="admin-places-map">
            <ToggleSwitch
              v-if="mapsFeature"
              :model-value="mapsOn"
              :disabled="saving"
              :label="t('admin-places-map')"
              :description="mapsDescription"
              @update:model-value="askMaps"
            />
            <div v-else class="flex flex-col gap-0.5 py-2">
              <span class="text-sm font-medium text-primary">{{ t('admin-places-map') }}</span>
              <span class="text-xs text-secondary">{{ t('admin-places-map-not-offered') }}</span>
            </div>
          </div>
          <div class="flex flex-wrap items-center justify-between gap-3 px-4 py-3" data-testid="admin-places-area">
            <div class="flex min-w-[min(100%,15rem)] flex-1 flex-col gap-0.5">
              <span class="text-sm font-medium text-primary">{{ t('admin-places-area') }}</span>
              <span class="text-xs text-secondary">{{ t('admin-places-area-desc') }}</span>
            </div>
            <div :class="{ 'pointer-events-none opacity-60': saving || !placesFeature }">
              <SegmentedControl
                :model-value="placesFeature?.state ?? 'shown'"
                :options="placesOptions"
                :aria-label="t('admin-places-area')"
                size="sm"
                @update:model-value="setFeature('places', $event)"
              />
            </div>
          </div>
          <div
            v-if="server.enabled && places && places.packs.length"
            class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
            data-testid="admin-places-country"
          >
            <div class="flex min-w-[min(100%,15rem)] flex-1 flex-col gap-0.5">
              <span class="text-sm font-medium text-primary">{{ t('admin-places-country') }}</span>
              <span class="text-xs text-secondary">
                {{
                  !defaultCountry
                    ? t('admin-places-country-none-desc')
                    : defaultCountry.covered
                      ? defaultCountry.from
                      : t('admin-places-country-not-covered')
                }}
              </span>
            </div>
            <span class="flex flex-wrap items-baseline gap-x-3 gap-y-1 text-sm">
              <span class="text-primary">{{ defaultCountry ? defaultCountry.name : t('admin-places-country-none') }}</span>
              <RouterLink :to="{ name: 'admin-regional' }" class="text-accent hover:underline" data-testid="admin-places-country-change">{{ t('admin-places-country-change') }}</RouterLink>
            </span>
          </div>
          <p v-if="featureError" class="px-4 py-3 text-sm text-status-error">{{ featureError }}</p>
        </div>
      </SectionCard>

      <!-- This server: read only, as set at startup. -->
      <SectionCard content-padding="" data-setting-anchor="places-server">
        <template #title>{{ t('admin-places-server-heading') }}</template>
        <dl class="flex flex-col divide-y divide-subtle">
          <div class="admin-row" data-testid="admin-places-server-maps">
            <dt class="admin-row-label">{{ t('admin-places-server-maps') }}</dt>
            <dd class="flex min-w-0 flex-col gap-0.5">
              <span class="text-sm text-primary">{{ server.enabled ? t('admin-places-on') : t('admin-places-off') }}</span>
              <span v-if="!hosted" class="setting-hint">
                <code>LOCATION_ENABLED</code>
                <span v-if="!server.enabled">{{ t('admin-places-hint-enabled') }}</span>
              </span>
            </dd>
          </div>
          <div class="admin-row" data-testid="admin-places-server-tiles">
            <dt class="admin-row-label">{{ t('admin-places-server-tiles') }}</dt>
            <dd class="flex min-w-0 flex-col gap-0.5">
              <span v-if="!server.enabled" class="text-sm text-secondary">{{ t('admin-places-not-read') }}</span>
              <span v-else-if="!server.host" class="text-sm text-primary">{{ t('admin-places-tiles-off') }}</span>
              <span v-else class="break-all text-sm text-primary">{{ server.base }}</span>
              <span v-if="!hosted" class="setting-hint">
                <code>TILE_BASE</code>
                <span>{{ t('admin-places-hint-tile-base') }}</span>
              </span>
            </dd>
          </div>
          <div class="admin-row" data-testid="admin-places-server-archive">
            <dt class="admin-row-label">{{ t('admin-places-server-archive') }}</dt>
            <dd class="flex min-w-0 flex-col gap-0.5">
              <span v-if="server.enabled && server.version" class="text-sm text-primary">{{ server.version }}</span>
              <span v-else class="text-sm text-secondary">{{ t('admin-places-not-read') }}</span>
              <span v-if="!hosted" class="setting-hint">
                <code>TILE_ARCHIVE_VERSION</code>
                <span>{{ t('admin-places-hint-archive') }}</span>
              </span>
            </dd>
          </div>
          <div class="admin-row" data-testid="admin-places-server-packs">
            <dt class="admin-row-label">{{ t('admin-places-server-packs') }}</dt>
            <dd class="flex min-w-0 flex-col gap-0.5">
              <span v-if="!server.enabled" class="text-sm text-secondary">{{ t('admin-places-not-read') }}</span>
              <span v-else-if="packsValue" class="text-sm text-primary">{{ packsValue }}</span>
              <span v-if="!hosted" class="setting-hint">
                <code>LOCATION_PACKS_DIR</code>
                <span>{{ t('admin-places-hint-packs') }}</span>
              </span>
            </dd>
          </div>
          <div v-if="server.enabled && server.host" class="admin-row" data-testid="admin-places-server-privacy">
            <dt class="admin-row-label">{{ t('admin-places-server-privacy') }}</dt>
            <dd class="flex min-w-0 flex-col gap-0.5">
              <span class="text-sm text-primary">{{ t('admin-places-privacy-tiles', { host: server.host }) }}</span>
              <a
                v-if="server.nosdesk"
                :href="NOSDESK_PRIVACY_URL"
                target="_blank"
                rel="noopener noreferrer"
                class="text-xs text-accent hover:underline"
                data-testid="admin-places-privacy-policy"
              >{{ t('place-credits-privacy-policy') }}</a>
            </dd>
          </div>
        </dl>
        <p v-if="!hosted" class="border-t border-subtle px-4 py-3 text-xs text-secondary">{{ t('admin-places-restart') }}</p>
      </SectionCard>

      <!-- Address packs: what search reads, and their licences. -->
      <SectionCard
        v-if="server.enabled && places?.location_enabled"
        data-setting-anchor="places-packs"
        content-padding=""
        action-to="/places/credits"
        :action-label="t('admin-places-credits-link')"
      >
        <template #title>{{ t('admin-places-packs-heading') }}</template>
        <ul class="flex flex-col divide-y divide-subtle" data-testid="admin-places-packs">
          <li
            v-for="pack in places.packs"
            :key="pack.file"
            class="grid grid-cols-1 gap-1 px-4 py-3 sm:grid-cols-[11rem_minmax(0,1fr)] sm:gap-4"
            :data-testid="`admin-places-pack-${pack.file}`"
          >
            <div class="flex min-w-0 flex-col gap-0.5">
              <span class="text-sm text-primary">{{ countryName(pack.country, locale) }}</span>
              <span class="font-mono text-xs text-secondary">{{ pack.file }}</span>
            </div>
            <div class="flex min-w-0 flex-col gap-0.5">
              <span class="text-sm text-primary">{{ pack.source }}</span>
              <span v-if="pack.licences.length" class="text-xs text-secondary">{{ pack.licences.map((l) => l.name).join(', ') }}</span>
              <span v-else-if="pack.notice" class="text-xs text-secondary">{{ t('admin-places-pack-licence-in-notice') }}</span>
              <span v-if="!pack.notice" class="text-xs text-status-warning" data-testid="admin-places-pack-no-notice">
                {{ t('admin-places-pack-no-notice', { file: `${pack.file}.NOTICE.txt` }) }}
              </span>
            </div>
          </li>
          <li v-if="places.packs.length === 0" class="px-4 py-3 text-sm text-secondary">
            {{ t('admin-places-packs-empty') }}
          </li>
          <template v-if="!hosted">
            <li
              v-for="skip in places.skipped"
              :key="skip.file"
              class="grid grid-cols-1 gap-1 px-4 py-3 sm:grid-cols-[11rem_minmax(0,1fr)] sm:gap-4"
              :data-testid="`admin-places-skipped-${skip.file}`"
            >
              <span class="min-w-0 break-all font-mono text-xs text-secondary">{{ skip.file }}</span>
              <span class="text-sm text-secondary">
                {{ skip.reason === 'unreviewed' ? t('admin-places-skipped-unreviewed') : t('admin-places-skipped-unreadable') }}
              </span>
            </li>
          </template>
        </ul>
      </SectionCard>

      <!-- Placed on the map: the workspace's map, while it's on. -->
      <SectionCard v-if="backfill" content-padding="" data-setting-anchor="places-backfill">
        <template #title>{{ t('admin-places-backfill-heading') }}</template>
        <dl class="flex flex-col divide-y divide-subtle" data-testid="admin-places-backfill">
          <div class="admin-row">
            <dt class="admin-row-label">{{ t('admin-places-backfill-addresses') }}</dt>
            <dd class="text-sm text-primary">{{ countsLine(backfill.addresses) }}</dd>
          </div>
          <div class="admin-row">
            <dt class="admin-row-label">{{ t('admin-places-backfill-sites') }}</dt>
            <dd class="text-sm text-primary">{{ countsLine(backfill.sites) }}</dd>
          </div>
          <div class="admin-row">
            <dt class="admin-row-label">{{ t('admin-places-backfill-jobs') }}</dt>
            <dd class="text-sm text-primary">{{ countsLine(backfill.open_tickets) }}</dd>
          </div>
          <div class="admin-row">
            <dt class="admin-row-label">{{ t('admin-places-backfill-status') }}</dt>
            <dd class="text-sm text-primary">{{ walkLine }}</dd>
          </div>
        </dl>
        <div
          v-if="notFound > 0 || retried !== null || retryError"
          class="flex flex-wrap items-center gap-3 border-t border-subtle px-4 py-3"
          data-testid="admin-places-retry"
        >
          <Button v-if="notFound > 0" size="sm" variant="secondary" :loading="retrying" @click="retry">
            {{ t('admin-places-retry') }}
          </Button>
          <span v-if="retryError" class="text-sm text-status-error">{{ retryError }}</span>
          <span v-else-if="retried !== null" class="text-sm text-secondary">{{ t('admin-places-retried', { count: retried }) }}</span>
          <span v-else class="text-xs text-secondary">{{ t('admin-places-retry-desc', { count: notFound }) }}</span>
        </div>
      </SectionCard>
    </div>

    <ConfirmModal
      :show="pendingMaps !== null"
      :variant="pendingMaps === 'off' ? 'warning' : 'info'"
      :title="pendingMaps === 'off' ? t('admin-places-map-off-title') : t('admin-places-map-on-title')"
      :message="
        pendingMaps === 'off'
          ? t('admin-places-map-off-message')
          : server.host
            ? t('admin-places-map-on-message', { host: server.host })
            : t('admin-places-map-on-message-no-tiles')
      "
      :confirm-label="pendingMaps === 'off' ? t('admin-places-map-off-confirm') : t('admin-places-map-on-confirm')"
      :loading="saving"
      @confirm="confirmMaps"
      @close="pendingMaps = null"
    />
  </div>
</template>

<style scoped>
.admin-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.25rem;
  padding: 0.75rem 1rem;
}
.setting-hint {
  display: flex;
  flex-wrap: wrap;
  column-gap: 0.5rem;
  font-size: var(--text-xs);
  color: var(--color-secondary);
}
.setting-hint > code {
  font-family: var(--font-mono, ui-monospace, monospace);
  color: var(--color-primary);
}
.admin-row-label {
  font-size: var(--text-sm);
  color: var(--color-secondary);
}
@media (min-width: 640px) {
  .admin-row {
    grid-template-columns: 11rem minmax(0, 1fr);
    gap: 1rem;
  }
}
</style>
