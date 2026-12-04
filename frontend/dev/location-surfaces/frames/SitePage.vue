<!--
Development only. Frame 6: the site page (02-experience.md 5.3), on desktop
and on a phone, and the same page narrowed to a location inside.

The page answers four questions in a fixed order: where it is, how to get
in, what is here now, what happened here. On desktop the map, the facts
and the Inside tree sit in a rail; on a phone they fold into one column in
that same order, the map first. Counts are words on the row. An asset away
for repair isn't listed: it isn't here. Its stand-in is, and says so.
-->
<script setup lang="ts">
import { computed } from 'vue'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import IconButton from '@/components/common/IconButton.vue'
import SectionCard from '@/components/common/SectionCard.vue'
import Chips from '../chrome/Chips.vue'
import DesktopShell from '../chrome/DesktopShell.vue'
import MapBox from '../chrome/MapBox.vue'
import PhoneShell from '../chrome/PhoneShell.vue'
import PlacePath from '../chrome/PlacePath.vue'
import TextAction from '../chrome/TextAction.vue'
import TimelineList from '../chrome/TimelineList.vue'
import TreeList from '../chrome/TreeList.vue'
import { ASSETS_BY_LOCATION, HEAD_OFFICE, OPEN_TICKETS, SITE_TIMELINE } from '../fixtures'
import { insideRows } from '../placeRows'

const props = defineProps<{ state: string; form: string }>()

const narrowed = computed(() => props.state === 'studio-b')
const phone = computed(() => props.form === 'phone')

const path = computed(() => (narrowed.value ? ['Head office', 'Level 1', 'Studio B'] : ['Head office']))
const title = computed(() => path.value[path.value.length - 1])
const counts = computed(() => (narrowed.value ? '4 assets · 1 open ticket · 1 stand-in' : HEAD_OFFICE.counts))
const tickets = computed(() => (narrowed.value ? OPEN_TICKETS.filter((t) => t.where === 'Studio B') : OPEN_TICKETS))
const assets = computed(() => (narrowed.value ? ASSETS_BY_LOCATION.filter((g) => g.location === 'Studio B') : ASSETS_BY_LOCATION))
const timeline = computed(() => (narrowed.value ? SITE_TIMELINE.filter((r) => r.facts.some((f) => f.text === 'Studio B')) : SITE_TIMELINE))
const inside = insideRows(HEAD_OFFICE.inside!)
const insideSelected = computed(() => (narrowed.value ? 'in/Level 1/Studio B' : null))
/** On a phone, Inside lists one level and each row pushes the page, narrowed. */
const insidePhone = HEAD_OFFICE.inside!
const facts = [
  ['Time zone', 'Melbourne'],
  ['Contact', 'Sam Okafor'],
]
</script>

<template>
  <!-- Desktop -->
  <DesktopShell v-if="!phone" active="places" workspace="Lakeside Broadcast">
    <header class="flex min-h-14 shrink-0 items-center gap-3 border-b border-default bg-surface px-6">
      <button type="button" class="flex items-center gap-1 rounded text-sm text-secondary hover:text-primary"><Icon name="chevronLeft" size="xs" /> Places</button>
      <p class="min-w-0 flex-1 truncate text-sm"><PlacePath :parts="path" /></p>
      <Button size="sm">Open in Maps</Button>
      <IconButton label="More" icon="moreHorizontal" variant="ghost" size="sm" />
    </header>

    <div class="flex min-h-0 flex-1 gap-6 overflow-y-auto p-6">
      <div class="flex min-w-0 flex-1 flex-col gap-5">
        <div class="flex flex-col gap-3">
          <div class="flex flex-col gap-0.5">
            <h1 class="text-xl font-semibold">{{ title }}</h1>
            <p class="text-sm text-secondary">{{ HEAD_OFFICE.address }}</p>
          </div>
          <div class="flex items-start justify-between gap-4">
            <p class="max-w-prose text-sm">{{ HEAD_OFFICE.notes }}</p>
            <TextAction class="text-sm">Edit</TextAction>
          </div>
          <div class="flex flex-col gap-0.5">
            <h2 class="text-xs font-medium text-secondary">Here now</h2>
            <p class="text-sm">{{ counts }}</p>
          </div>
        </div>

        <SectionCard content-padding="">
          <template #title>Stand-ins here</template>
          <div class="flex items-baseline gap-3 px-3 py-2 text-sm">
            <a href="#" class="w-44 shrink-0 font-medium hover:underline" @click.prevent>Loaner camera 4</a>
            <span class="min-w-0 flex-1 text-secondary">for Camera 2 · Studio B · since 23 Nov</span>
            <TextAction>End stand-in</TextAction>
          </div>
        </SectionCard>

        <SectionCard content-padding="">
          <template #title>Open tickets</template>
          <ul class="flex flex-col divide-y divide-default">
            <li v-for="t in tickets" :key="t.number" class="flex items-baseline gap-3 px-3 py-2 text-sm">
              <span class="w-10 shrink-0 tabular-nums text-secondary">#{{ t.number }}</span>
              <a href="#" class="min-w-0 flex-1 truncate font-medium hover:underline" @click.prevent>{{ t.title }}</a>
              <span v-if="!narrowed" class="w-28 shrink-0 text-secondary">{{ t.where }}</span>
              <span class="w-28 shrink-0 text-secondary">{{ t.who }}</span>
            </li>
          </ul>
        </SectionCard>

        <SectionCard content-padding="">
          <template #title>Assets</template>
          <template v-if="!narrowed" #headerActions>
            <Chips :options="['All', 'Level 1', 'Level 2', 'Rack room']" selected="Level 1" label="Assets by location" />
          </template>
          <div v-for="g in assets" :key="g.location" class="flex flex-col border-b border-default last:border-b-0">
            <h3 v-if="!narrowed" class="px-3 pt-2 text-xs font-medium text-secondary">{{ g.location }}</h3>
            <ul class="flex flex-col py-1">
              <li v-for="a in g.assets" :key="a.tag" class="flex items-baseline gap-3 px-3 py-1 text-sm">
                <a href="#" class="w-44 shrink-0 hover:underline" @click.prevent>{{ a.name }}</a>
                <span class="w-24 shrink-0 tabular-nums text-secondary">{{ a.tag }}</span>
                <span class="min-w-0 flex-1 text-secondary">{{ a.facts }}</span>
              </li>
            </ul>
          </div>
        </SectionCard>

        <SectionCard content-padding="">
          <template #title>Timeline</template>
          <template #headerActions>
            <Chips :options="['All', 'Moves', 'Stand-ins', 'Tickets', 'Work']" selected="All" label="Timeline" />
          </template>
          <TimelineList :rows="timeline" />
        </SectionCard>
      </div>

      <aside class="flex shrink-0 flex-col gap-4" :style="{ width: '340px' }">
        <div class="flex flex-col gap-2">
          <div class="aspect-[4/3] overflow-hidden rounded-xl border border-default">
            <MapBox :pins="[HEAD_OFFICE.pin!]" :fallback-foot="false" :zoom="15" :label="`Map of ${title}`" />
          </div>
          <TextAction class="self-start text-sm">Move pin</TextAction>
        </div>
        <dl class="flex flex-col gap-1.5 text-sm">
          <div v-for="[k, v] in facts" :key="k" class="flex gap-3">
            <dt class="w-24 shrink-0 text-secondary">{{ k }}</dt>
            <dd>{{ v }}</dd>
          </div>
        </dl>
        <SectionCard content-padding="p-1.5">
          <template #title>Inside</template>
          <template #headerActions><TextAction class="text-xs">Add</TextAction></template>
          <TreeList :rows="inside" :selected="insideSelected" />
        </SectionCard>
      </aside>
    </div>
  </DesktopShell>

  <!-- Phone -->
  <PhoneShell v-else :back="narrowed ? 'Head office' : 'Places'" nav="more">
    <template #title>
      <p class="min-w-0 truncate text-base font-semibold"><PlacePath :parts="path" collapse /></p>
    </template>
    <template #trailing>
      <IconButton label="More" icon="moreHorizontal" variant="ghost" :tooltip="false" />
    </template>

    <div class="flex flex-col gap-5 p-4">
      <section class="flex flex-col gap-3" aria-label="Where it is">
        <div class="aspect-video overflow-hidden rounded-xl border border-default">
          <MapBox :pins="[HEAD_OFFICE.pin!]" :interactive="false" :fallback-foot="false" :zoom="15" :label="`Map of ${title}`" />
        </div>
        <p class="text-base font-medium">{{ HEAD_OFFICE.address }}</p>
        <div class="flex items-center gap-5">
          <Button>Open in Maps</Button>
          <TextAction>Move pin</TextAction>
        </div>
      </section>

      <p class="text-base">{{ HEAD_OFFICE.notes }}</p>

      <section class="flex flex-col gap-1" aria-labelledby="site-here">
        <h2 id="site-here" class="text-sm font-medium text-secondary">Here now</h2>
        <p class="text-base">{{ counts }}</p>
      </section>

      <section class="flex flex-col gap-1" aria-labelledby="site-standins">
        <h2 id="site-standins" class="text-sm font-medium text-secondary">Stand-ins here</h2>
        <div class="flex flex-col">
          <p class="text-base font-medium">Loaner camera 4</p>
          <p class="text-sm text-secondary">for Camera 2 · Studio B · since 23 Nov</p>
        </div>
      </section>

      <section v-if="!narrowed" class="flex flex-col gap-1" aria-labelledby="site-inside">
        <h2 id="site-inside" class="text-sm font-medium text-secondary">Inside</h2>
        <ul class="flex flex-col divide-y divide-default border-y border-default">
          <li v-for="n in insidePhone" :key="n.name">
            <a href="#" class="flex min-h-11 items-center gap-2 text-base" @click.prevent>
              <span class="min-w-0 flex-1">{{ n.name }}</span>
              <span class="text-sm tabular-nums text-secondary">{{ n.assets }}</span>
              <Icon name="chevronRight" size="sm" class="text-tertiary" />
            </a>
          </li>
        </ul>
      </section>

      <section class="flex flex-col gap-1" aria-labelledby="site-tickets">
        <h2 id="site-tickets" class="text-sm font-medium text-secondary">Open tickets</h2>
        <ul class="flex flex-col divide-y divide-default border-y border-default">
          <li v-for="t in tickets" :key="t.number" class="flex flex-col py-2">
            <a href="#" class="text-base font-medium" @click.prevent>{{ t.title }}</a>
            <p class="text-sm text-secondary">{{ [`#${t.number}`, narrowed ? '' : t.where, t.who].filter(Boolean).join(' · ') }}</p>
          </li>
        </ul>
      </section>

      <section class="flex flex-col gap-2" aria-labelledby="site-assets">
        <h2 id="site-assets" class="text-sm font-medium text-secondary">Assets</h2>
        <Chips v-if="!narrowed" :options="['All', 'Level 1', 'Level 2', 'Rack room']" selected="Level 1" label="Assets by location" class="-mx-4 px-4" />
        <div v-for="g in assets" :key="g.location" class="flex flex-col">
          <h3 v-if="!narrowed" class="text-sm text-secondary">{{ g.location }}</h3>
          <ul class="flex flex-col divide-y divide-default border-y border-default">
            <li v-for="a in g.assets" :key="a.tag" class="flex flex-col py-2">
              <a href="#" class="text-base" @click.prevent>{{ a.name }}</a>
              <p class="text-sm text-secondary">{{ a.tag }} · {{ a.facts }}</p>
            </li>
          </ul>
        </div>
      </section>

      <section class="flex flex-col gap-2" aria-labelledby="site-timeline">
        <h2 id="site-timeline" class="text-sm font-medium text-secondary">Timeline</h2>
        <Chips :options="['All', 'Moves', 'Stand-ins', 'Tickets', 'Work']" selected="All" label="Timeline" class="-mx-4 px-4" />
        <TimelineList :rows="timeline" class="-mx-4 px-1" />
      </section>
    </div>
  </PhoneShell>
</template>
