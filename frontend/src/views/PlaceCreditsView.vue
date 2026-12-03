<script setup lang="ts">
/**
 * Who made the map. Every map's credit links here, and so does Admin >
 * Places: OpenStreetMap's credit and licence in full, the tiles and what
 * draws them, and the notice of every address pack this server searches,
 * with its licences. Then what a map sends where.
 *
 * Staff only, as maps are: the portal draws none. The credits are legal
 * wording and stay in English (M8); the labels around them follow the
 * reader's language. The tile host comes from the instance config, so the
 * map's credits draw at once; the packs come from `GET /api/location/credits`.
 */
import { computed } from 'vue'
import BackButton from '@/components/common/BackButton.vue'
import PageTitleSlot from '@/components/PageTitleSlot.vue'
import NoticeText from '@/components/location/NoticeText.vue'
import { countryName } from '@/components/places/picker/pickerModel'
import {
  APACHE_2_URL,
  CC_BY_4_URL,
  ESA_CREDIT,
  ESA_WORLDCOVER_URL,
  NATURAL_EARTH_URL,
  NOSDESK_PRIVACY_URL,
  ODBL_URL,
  OSM_COPYRIGHT_URL,
  OSM_CREDIT,
  PROTOMAPS_CREDIT,
  PROTOMAPS_URL,
  RENDERER_LICENCE,
  RENDERER_NAME,
  RENDERER_URL,
  isNosdeskTileHost,
  tileHost,
} from '@/components/location/mapCredits'
import { useWorkspaceQuery } from '@/queries/workspaceQuery'
import {
  getTileArchiveVersion,
  getTileBase,
  instanceConfigResolvedRef,
  isLocationEnabled,
} from '@nosdesk/core/services/instanceConfig'
import { placesAdminService } from '@nosdesk/core/services/placesAdminService'
import { getDateConfig } from '@nosdesk/core/utils/dateUtils'

const creditsQuery = useWorkspaceQuery({
  key: ['location', 'credits'],
  query: () => placesAdminService.getCredits(),
  staleTime: 5 * 60_000,
})

const server = computed(() => {
  // The instance settings are plain values; this ref says when they land.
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

const packs = computed(() => creditsQuery.data.value?.packs ?? [])
const packsLoaded = computed(() => creditsQuery.data.value != null)
const locale = computed(() => getDateConfig().defaultLocale)
const number = computed(() => new Intl.NumberFormat(locale.value))
</script>

<template>
  <div class="flex flex-col" data-testid="place-credits">
    <PageTitleSlot class="mx-2.5 mt-3" />

    <div class="mx-auto flex w-full max-w-3xl flex-col gap-6 px-4 py-4 sm:px-6">
      <BackButton fallback-route="/places" :label="$t('places-title')" compact />

      <!-- The map: whose data, what draws it, where it comes from. -->
      <section class="flex flex-col gap-2" aria-labelledby="credits-map">
        <h2 id="credits-map" class="text-base font-semibold text-primary">{{ $t('place-credits-map-heading') }}</h2>
        <dl class="divide-y divide-subtle rounded-lg border border-default bg-surface">
          <div class="credits-row" data-testid="credits-osm">
            <dt>{{ $t('place-credits-map-data') }}</dt>
            <dd class="flex flex-col gap-1">
              <span>
                &copy;
                <a :href="OSM_COPYRIGHT_URL" target="_blank" rel="noopener noreferrer" class="credits-link">{{ OSM_CREDIT }}</a>
              </span>
              <span class="text-secondary">
                Contains information from
                <a :href="OSM_COPYRIGHT_URL" target="_blank" rel="noopener noreferrer" class="credits-link">OpenStreetMap</a>,
                which is made available here under the
                <a :href="ODBL_URL" target="_blank" rel="noopener noreferrer" class="credits-link">Open Database License (ODbL)</a>.
              </span>
            </dd>
          </div>
          <div class="credits-row">
            <dt>{{ $t('place-credits-basemap') }}</dt>
            <dd class="flex flex-col gap-1">
              <span>
                <a :href="PROTOMAPS_URL" target="_blank" rel="noopener noreferrer" class="credits-link">{{ PROTOMAPS_CREDIT }}</a>
                &copy;
                <a :href="OSM_COPYRIGHT_URL" target="_blank" rel="noopener noreferrer" class="credits-link">OpenStreetMap</a>
              </span>
              <span class="text-secondary">
                Made with
                <a :href="NATURAL_EARTH_URL" target="_blank" rel="noopener noreferrer" class="credits-link">Natural Earth</a>.
              </span>
            </dd>
          </div>
          <div class="credits-row">
            <dt>{{ $t('place-credits-landcover') }}</dt>
            <dd class="flex flex-col gap-1">
              <span>{{ ESA_CREDIT }}</span>
              <span class="text-secondary">
                <a :href="ESA_WORLDCOVER_URL" target="_blank" rel="noopener noreferrer" class="credits-link">ESA WorldCover</a>,
                <a :href="CC_BY_4_URL" target="_blank" rel="noopener noreferrer" class="credits-link">CC BY 4.0</a>
              </span>
            </dd>
          </div>
          <div class="credits-row">
            <dt>{{ $t('place-credits-renderer') }}</dt>
            <dd>
              <a :href="RENDERER_URL" target="_blank" rel="noopener noreferrer" class="credits-link">{{ RENDERER_NAME }}</a>,
              <a :href="APACHE_2_URL" target="_blank" rel="noopener noreferrer" class="credits-link">{{ RENDERER_LICENCE }}</a>
            </dd>
          </div>
          <div class="credits-row" data-testid="credits-tiles">
            <dt>{{ $t('place-credits-tiles-from') }}</dt>
            <dd v-if="!server.enabled" class="text-secondary">{{ $t('place-credits-maps-off') }}</dd>
            <dd v-else-if="!server.host" class="text-secondary">{{ $t('place-credits-tiles-off') }}</dd>
            <dd v-else class="flex flex-col gap-1">
              <span class="break-all">{{ server.host }}</span>
              <span v-if="server.version" class="text-secondary">{{ $t('place-credits-archive', { version: server.version }) }}</span>
            </dd>
          </div>
        </dl>
      </section>

      <!-- Address search: each pack's notice, word for word. -->
      <section v-if="server.enabled" class="flex flex-col gap-2" aria-labelledby="credits-packs">
        <h2 id="credits-packs" class="text-base font-semibold text-primary">{{ $t('place-credits-packs-heading') }}</h2>
        <p v-if="packsLoaded && packs.length === 0" class="text-sm text-secondary" data-testid="credits-no-packs">
          {{ $t('place-credits-no-packs') }}
        </p>
        <article
          v-for="pack in packs"
          :key="pack.file"
          class="flex flex-col gap-2 rounded-lg border border-default bg-surface px-4 py-3"
          :data-testid="`credits-pack-${pack.file}`"
        >
          <header class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-0.5">
            <h3 class="text-sm font-medium text-primary">{{ countryName(pack.country, locale) }}</h3>
            <span class="font-mono text-xs text-secondary">{{ pack.file }}</span>
          </header>
          <p class="text-xs text-secondary">
            {{ $t('place-credits-pack-data', { source: pack.source, count: number.format(pack.addresses) }) }}
          </p>
          <p v-if="pack.notice" class="whitespace-pre-line text-sm text-primary" data-testid="credits-pack-notice">
            <NoticeText :text="pack.notice" />
          </p>
          <p v-else class="text-sm text-secondary" data-testid="credits-pack-no-notice">{{ $t('place-credits-pack-no-notice') }}</p>
          <p v-if="pack.licences.length || pack.sources_url" class="flex flex-wrap gap-x-3 gap-y-1 text-xs">
            <template v-for="licence in pack.licences" :key="licence.name">
              <a v-if="licence.url" :href="licence.url" target="_blank" rel="noopener noreferrer" class="credits-link text-secondary">{{ licence.name }}</a>
              <span v-else class="text-secondary">{{ licence.name }}</span>
            </template>
            <a
              v-if="pack.sources_url"
              :href="pack.sources_url"
              target="_blank"
              rel="noopener noreferrer"
              class="credits-link text-secondary"
            >{{ $t('place-credits-pack-sources') }}</a>
          </p>
        </article>
      </section>

      <!-- What a map sends where. -->
      <section class="flex flex-col gap-2" aria-labelledby="credits-privacy">
        <h2 id="credits-privacy" class="text-base font-semibold text-primary">{{ $t('place-credits-privacy-heading') }}</h2>
        <dl class="divide-y divide-subtle rounded-lg border border-default bg-surface">
          <div v-if="server.enabled && server.host" class="credits-row" data-testid="credits-privacy-tiles">
            <dt>{{ $t('place-credits-map-tiles') }}</dt>
            <dd class="flex flex-col gap-1">
              <span>{{ $t('place-credits-privacy-tiles', { host: server.host }) }}</span>
              <span v-if="server.nosdesk" class="text-secondary">
                {{ $t('place-credits-privacy-tile-logs') }}
                <a :href="NOSDESK_PRIVACY_URL" target="_blank" rel="noopener noreferrer" class="credits-link" data-testid="credits-privacy-policy">{{ $t('place-credits-privacy-policy') }}</a>
              </span>
            </dd>
          </div>
          <div v-if="server.enabled" class="credits-row">
            <dt>{{ $t('place-credits-packs-heading') }}</dt>
            <dd>{{ $t('place-credits-privacy-search') }}</dd>
          </div>
          <div class="credits-row">
            <dt>{{ $t('location-map-open-in-maps') }}</dt>
            <dd>{{ $t('place-credits-privacy-open-in-maps') }}</dd>
          </div>
        </dl>
      </section>
    </div>
  </div>
</template>

<style scoped>
.credits-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.25rem;
  padding: 0.75rem 1rem;
  font-size: var(--text-sm);
}
.credits-row > dt {
  color: var(--color-secondary);
}
.credits-row > dd {
  color: var(--color-primary);
  min-width: 0;
}
@media (min-width: 640px) {
  .credits-row {
    grid-template-columns: 9rem minmax(0, 1fr);
    gap: 1rem;
  }
}
.credits-link {
  text-decoration: underline;
  text-underline-offset: 2px;
}
.credits-link:hover {
  color: var(--color-accent-text);
}
</style>
