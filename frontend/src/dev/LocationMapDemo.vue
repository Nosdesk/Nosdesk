<!--
Development only: every state of <LocationMap> on one page, against the
public test Worker. See dev/location-map.html. The copy here is for
developers and isn't translated.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { ConfigProvider, TooltipProvider } from 'reka-ui'

import Button from '@/components/common/Button.vue'
import LocationMap from '@/components/location/LocationMap.vue'
import type { MapPin } from '@/components/location/types'
import type { MapStatus } from '@/components/location/mapEngine'
import { useThemeStore } from '@/stores/theme'
import { SPIKE_TILE_SOURCE, type LatLon, type TileSource } from '@nosdesk/core/utils/mapTiles'

const theme = useThemeStore()
const q = new URLSearchParams(location.search)
/** A host that can't resolve: `.invalid` never does. */
const deadSource: TileSource = { scheme: 'spike', base: 'https://tiles.example.invalid' }
/** "Kill tiles" points every map at the dead host. A map that has loaded
 *  treats a later failure as a gap, so the switch reloads the page. */
const tilesOff = q.get('tiles') === 'off'
const source: TileSource = tilesOff ? deadSource : SPIKE_TILE_SOURCE
const bigText = ref(q.get('scale') === '1.5')
function setText(big: boolean): void {
  bigText.value = big
  if (big) document.documentElement.style.setProperty('--user-text-scale', '1.5')
  else document.documentElement.style.removeProperty('--user-text-scale')
}
function toggleTiles(): void {
  const next = new URLSearchParams(location.search)
  if (tilesOff) next.delete('tiles')
  else next.set('tiles', 'off')
  location.search = next.toString()
}

const card: MapPin[] = [
  { id: 'office', label: '2 Swanston St, Melbourne VIC 3000', lat: -37.8179, lon: 144.9671, precision: 'house', placeConfirmed: true },
]
const street: MapPin[] = [
  { id: 'street', label: 'Collins St, Melbourne VIC', lat: -37.815, lon: 144.966, precision: 'street', placeConfirmed: true },
]
const town: MapPin[] = [
  { id: 'town', label: 'Windsor VIC 3181', lat: -37.8559, lon: 144.9925, precision: 'locality', locality: 'Windsor' },
]

/** A job card that says the address, the reason and Open in Maps itself. */
const job: MapPin[] = [
  { id: 'job', label: 'Earl St, Windsor VIC 3181', address: 'Earl St, Windsor VIC 3181', lat: -37.8563, lon: 144.9905, precision: 'street', placeConfirmed: true },
]

const sites: MapPin[] = [
  { id: 'hq', label: 'Head office, 120 Collins St', lat: -37.8146, lon: 144.9703, precision: 'house', placeConfirmed: true },
  { id: 'annex', label: 'Annex, 101 Collins St', lat: -37.8141, lon: 144.9712, precision: 'house', placeConfirmed: true },
  { id: 'studio', label: 'Studio B, 90 Flinders Ln', lat: -37.8158, lon: 144.9697, precision: 'house', placeConfirmed: true },
  { id: 'docklands', label: 'Docklands depot', lat: -37.8166, lon: 144.9458, precision: 'house', placeConfirmed: true },
  { id: 'southbank', label: 'Southbank store', lat: -37.823, lon: 144.965, precision: 'house', placeConfirmed: true },
  { id: 'carlton', label: 'Carlton clinic', lat: -37.8001, lon: 144.9671, precision: 'street', placeConfirmed: true },
  { id: 'fitzroy', label: 'Fitzroy workshop', lat: -37.7984, lon: 144.9785, precision: 'house', placeConfirmed: false },
  { id: 'richmond', label: 'Richmond', lat: -37.8183, lon: 144.998, precision: 'locality', locality: 'Richmond' },
  { id: 'laverton', label: 'Warehouse, Laverton North', lat: -37.8357, lon: 144.7975, precision: 'house', placeConfirmed: true },
]
const selected = ref<string | null>(null)
const highlighted = ref<string | null>(null)

/** A phone-width Places map whose selected site lands by the zoom buttons,
 *  with a neighbour holding its other side. */
const corner: MapPin[] = [
  { id: 'north', label: 'North yard', lat: -37.7905, lon: 144.9905, precision: 'house', placeConfirmed: true },
  { id: 'mill', label: 'Mill St store', lat: -37.7925, lon: 144.9795, precision: 'house', placeConfirmed: true },
  { id: 'west', label: 'West yard', lat: -37.8251, lon: 144.9001, precision: 'house', placeConfirmed: true },
  { id: 'south', label: 'South depot', lat: -37.8452, lon: 144.9468, precision: 'house', placeConfirmed: true },
]
const cornerSelected = ref<string | null>('north')

const drop = ref<LatLon | null>(null)
const dropAt = computed(() => (drop.value ? `${drop.value.lat.toFixed(5)}, ${drop.value.lon.toFixed(5)}` : 'none yet'))

const movable = ref<MapPin[]>([
  { id: 'entrance', label: 'Site entrance', lat: -37.8136, lon: 144.9631, precision: null, source: 'manual', draggable: true },
])
function onMove(p: { id: string; lat: number; lon: number }): void {
  movable.value = movable.value.map((m) => (m.id === p.id ? { ...m, lat: p.lat, lon: p.lon } : m))
}
const movedTo = computed(() => `${movable.value[0].lat.toFixed(5)}, ${movable.value[0].lon.toFixed(5)}`)

const perth: MapPin[] = [
  { id: 'perth', label: '100 St Georges Tce, Perth WA 6000', lat: -31.9559, lon: 115.8573, precision: 'house', placeConfirmed: true },
  { id: 'subiaco', label: 'Subiaco branch', lat: -31.9485, lon: 115.8247, precision: 'house', placeConfirmed: true },
  { id: 'fremantle', label: 'Fremantle', lat: -32.0569, lon: 115.7439, precision: 'locality', locality: 'Fremantle' },
]
const failSelected = ref<string | null>('perth')

/** My day: jobs numbered in the day's order (not a route). The first two
 *  are a street apart, and the third and fourth are at one address, so the
 *  pins fan apart with leaders to their true points. */
const day: MapPin[] = [
  { id: 'j1', order: 1, label: '9:00 Leaking tap, Richmond', lat: -37.8183, lon: 144.9969, precision: 'house', placeConfirmed: true },
  { id: 'j2', order: 2, label: '10:30 Hot water, Richmond', lat: -37.8172, lon: 144.9985, precision: 'house', placeConfirmed: true },
  { id: 'j3', order: 3, label: '1:00 Blocked drain, Windsor', lat: -37.8559, lon: 144.9925, precision: 'house', placeConfirmed: true },
  { id: 'j4', order: 4, label: '2:00 Gas check, Windsor', lat: -37.8559, lon: 144.9925, precision: 'house', placeConfirmed: true },
  { id: 'j5', order: 5, label: '3:30 Quote, St Kilda', lat: -37.8676, lon: 144.9809, precision: 'locality', locality: 'St Kilda' },
]
const failStatus = ref<MapStatus>('loading')
</script>

<template>
  <ConfigProvider teleport-to="#overlays">
    <TooltipProvider :delay-duration="300">
      <main class="flex min-h-screen flex-col gap-4 bg-app p-4 text-primary md:p-6">
        <header class="flex flex-wrap items-center justify-between gap-3">
          <div class="flex flex-col gap-1">
            <h1 class="text-lg font-semibold">LocationMap</h1>
            <p class="text-xs text-secondary">Development demo. Tiles from {{ source.base }}.</p>
          </div>
          <div class="flex flex-wrap gap-2">
            <Button size="sm" :variant="theme.isDarkMode ? 'secondary' : 'primary'" @click="theme.setTheme('light')">Light</Button>
            <Button size="sm" :variant="theme.isDarkMode ? 'primary' : 'secondary'" @click="theme.setTheme('dark')">Dark</Button>
            <Button size="sm" :variant="bigText ? 'secondary' : 'primary'" @click="setText(false)">Text 100%</Button>
            <Button size="sm" :variant="bigText ? 'primary' : 'secondary'" @click="setText(true)">Text 150%</Button>
            <Button size="sm" :variant="tilesOff ? 'primary' : 'secondary'" @click="toggleTiles">
              {{ tilesOff ? 'Tiles off' : 'Kill tiles' }}
            </Button>
          </div>
        </header>

        <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
          <section class="flex flex-col gap-2" data-demo="card">
            <h2 class="text-sm font-semibold">One pin, static card</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="card" :tile-source="source" :interactive="false" label="Map of 2 Swanston St" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="job-card">
            <h2 class="text-sm font-semibold">A card that says the address itself (no foot line, no chip)</h2>
            <div class="flex flex-col gap-3">
              <div class="aspect-video overflow-hidden rounded-lg border border-default">
                <LocationMap
                  :pins="job"
                  :tile-source="source"
                  :interactive="false"
                  :fallback-foot="false"
                  :approximate-chip="false"
                  label="Map of Earl St, Windsor"
                />
              </div>
              <div class="flex flex-col gap-0.5">
                <p class="text-base font-medium">Earl St, Windsor VIC 3181</p>
                <p class="text-sm text-secondary">Approximate: matched the street, not the house</p>
              </div>
              <Button class="self-start">Open in Maps</Button>
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="street">
            <h2 class="text-sm font-semibold">Approximate, street (hollow pin)</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="street" :tile-source="source" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="town">
            <h2 class="text-sm font-semibold">Approximate, town (circle, no pin)</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="town" :tile-source="source" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="narrow">
            <h2 class="text-sm font-semibold">A narrow card: the credit folds into © after five seconds</h2>
            <div class="h-40 w-64 max-w-full overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="card" :tile-source="source" :interactive="false" label="Map of 2 Swanston St" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="corner">
            <h2 class="text-sm font-semibold">Selected by the zoom buttons, phone width</h2>
            <div class="h-64 w-[343px] max-w-full overflow-hidden rounded-lg border border-default">
              <LocationMap v-model:selected="cornerSelected" :pins="corner" :tile-source="source" selectable :cooperative="false" label="Sites" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="drop">
            <h2 class="text-sm font-semibold">Drop a pin (fixed centre)</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :tile-source="source" center-pin :center="{ lat: -37.8136, lon: 144.9631 }" :zoom="16" @center="drop = $event" />
            </div>
            <p class="text-xs text-secondary" data-testid="drop-at">Centre: {{ dropAt }}</p>
          </section>

          <section class="flex flex-col gap-2 lg:col-span-2" data-demo="places">
            <h2 class="text-sm font-semibold">Places: clusters, selection and a linked list</h2>
            <div class="flex flex-col gap-3 md:flex-row">
              <ul class="flex flex-col gap-0.5 md:w-64" aria-label="Sites">
                <li v-for="s in sites" :key="s.id">
                  <button
                    type="button"
                    class="w-full rounded-md px-2 py-1 text-left text-sm"
                    :class="[s.id === selected ? 'bg-surface-hover font-semibold' : '', s.id === highlighted ? 'bg-surface-alt' : '']"
                    :data-site="s.id"
                    @click="selected = s.id"
                    @pointerenter="highlighted = s.id"
                    @pointerleave="highlighted = null"
                  >
                    {{ s.label }}
                  </button>
                </li>
              </ul>
              <div class="h-80 overflow-hidden rounded-lg border border-default md:flex-1">
                <LocationMap
                  v-model:selected="selected"
                  v-model:highlighted="highlighted"
                  :pins="sites"
                  :tile-source="source"
                  selectable
                  :cooperative="false"
                  label="Sites"
                />
              </div>
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="day">
            <h2 class="text-sm font-semibold">My day (numbered, in order; close ones fan apart)</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="day" :tile-source="source" label="Today's jobs" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="day-failed">
            <h2 class="text-sm font-semibold">My day, tile host unreachable</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="day" :tile-source="deadSource" label="Today's jobs" />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="draggable">
            <h2 class="text-sm font-semibold">Draggable pin (desktop)</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="movable" :tile-source="source" @move="onMove" />
            </div>
            <p class="text-xs text-secondary" data-testid="moved-to">{{ movedTo }}</p>
          </section>

          <section class="flex flex-col gap-2" data-demo="failure">
            <h2 class="text-sm font-semibold">Tile host unreachable</h2>
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <LocationMap
                v-model:selected="failSelected"
                :pins="perth"
                :tile-source="deadSource"
                selectable
                @status="failStatus = $event"
              />
            </div>
            <p class="text-xs text-secondary">Status: {{ failStatus }}</p>
          </section>
        </div>
      </main>
    </TooltipProvider>
  </ConfigProvider>
</template>
