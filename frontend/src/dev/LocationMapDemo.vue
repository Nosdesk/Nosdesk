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
import { SPIKE_TILE_SOURCE, type TileSource } from '@nosdesk/core/utils/mapTiles'

const theme = useThemeStore()
const source = SPIKE_TILE_SOURCE
/** A host that can't resolve: `.invalid` never does. */
const deadSource: TileSource = { scheme: 'spike', base: 'https://tiles.example.invalid' }

const single: MapPin[] = [
  { id: 'office', label: '2 Swanston St, Melbourne VIC 3000', lat: -37.8179, lon: 144.9671, precision: 'house', placeConfirmed: true },
]

const sites: MapPin[] = [
  { id: 'hq', label: 'Head office, 120 Collins St', lat: -37.8146, lon: 144.9703, precision: 'house', placeConfirmed: true },
  { id: 'docklands', label: 'Docklands depot', lat: -37.8166, lon: 144.9458, precision: 'house', placeConfirmed: true },
  { id: 'southbank', label: 'Southbank store', lat: -37.823, lon: 144.965, precision: 'house', placeConfirmed: true },
  { id: 'carlton', label: 'Carlton clinic', lat: -37.8001, lon: 144.9671, precision: 'street', placeConfirmed: true },
  { id: 'richmond', label: 'Richmond office', lat: -37.8183, lon: 144.998, precision: 'locality', placeConfirmed: true },
]
const selected = ref<string | null>('hq')
const selectedLabel = computed(() => sites.find((s) => s.id === selected.value)?.label ?? 'None')

const movable = ref<MapPin[]>([
  { id: 'entrance', label: 'Site entrance', lat: -37.8136, lon: 144.9631, precision: 'house', source: 'manual', draggable: true },
])
function onMove(p: { id: string; lat: number; lon: number }): void {
  movable.value = movable.value.map((m) => (m.id === p.id ? { ...m, lat: p.lat, lon: p.lon } : m))
}
const movedTo = computed(() => `${movable.value[0].lat.toFixed(5)}, ${movable.value[0].lon.toFixed(5)}`)

const approximate: MapPin[] = [
  { id: 'street', label: 'Collins St, Melbourne VIC', lat: -37.815, lon: 144.966, precision: 'street', placeConfirmed: true },
]

const failing: MapPin[] = [
  { id: 'perth', label: '100 St Georges Tce, Perth WA 6000', lat: -31.9559, lon: 115.8573, precision: 'house', placeConfirmed: true },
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
          <div class="flex gap-2">
            <Button size="sm" :variant="theme.isDarkMode ? 'secondary' : 'primary'" @click="theme.setTheme('light')">Light</Button>
            <Button size="sm" :variant="theme.isDarkMode ? 'primary' : 'secondary'" @click="theme.setTheme('dark')">Dark</Button>
          </div>
        </header>

        <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
          <section class="flex flex-col gap-2" data-demo="single">
            <h2 class="text-sm font-semibold">One pin</h2>
            <div class="h-60 overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="single" :tile-source="source" label="Map of 2 Swanston St" cooperative />
            </div>
          </section>

          <section class="flex flex-col gap-2" data-demo="approximate">
            <h2 class="text-sm font-semibold">Approximate pin</h2>
            <div class="h-60 overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="approximate" :tile-source="source" cooperative />
            </div>
          </section>

          <section class="flex flex-col gap-2 lg:col-span-2" data-demo="many">
            <h2 class="text-sm font-semibold">Many pins, selectable</h2>
            <div class="h-72 overflow-hidden rounded-lg border border-default">
              <LocationMap v-model:selected="selected" :pins="sites" :tile-source="source" selectable label="Sites" />
            </div>
            <p class="text-xs text-secondary">Selected: {{ selectedLabel }}</p>
          </section>

          <section class="flex flex-col gap-2" data-demo="draggable">
            <h2 class="text-sm font-semibold">Draggable pin</h2>
            <div class="h-60 overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="movable" :tile-source="source" cooperative @move="onMove" />
            </div>
            <p class="text-xs text-secondary" data-testid="moved-to">{{ movedTo }}</p>
          </section>

          <section class="flex flex-col gap-2" data-demo="failure">
            <h2 class="text-sm font-semibold">Tile host unreachable</h2>
            <div class="h-60 overflow-hidden rounded-lg border border-default">
              <LocationMap :pins="failing" :tile-source="deadSource" cooperative @status="failStatus = $event" />
            </div>
            <p class="text-xs text-secondary">Status: {{ failStatus }}</p>
          </section>
        </div>
      </main>
    </TooltipProvider>
  </ConfigProvider>
</template>
