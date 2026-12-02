<!--
Development only. Frame 1: the job on a phone (02-experience.md 8.2).

The grid: one 16 px gutter that the title, the map card, the address and
the description all sit on. Three sizes: the title, the body and the
secondary. The place block reads in the order a tech at the door needs:
the map, the address, how sure the pin is, then the one filled button.
-->
<script setup lang="ts">
import { computed } from 'vue'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import IconButton from '@/components/common/IconButton.vue'
import type { MapPin } from '@/components/location/types'
import MapBox from '../chrome/MapBox.vue'
import PhoneShell from '../chrome/PhoneShell.vue'
import PlacePath from '../chrome/PlacePath.vue'
import TextAction from '../chrome/TextAction.vue'
import { HEAD_OFFICE, JOB_PINS } from '../fixtures'

const props = defineProps<{ state: string }>()

interface Shown {
  pin: MapPin
  /** The site and location, when the place is one. */
  path?: string[]
  address: string
  /** Why the pin is approximate, in words. Never shown without its reason. */
  reason?: string
  /** What is known about the place, as a link to it. */
  here: string
}

const atSite = computed(() => props.state === 'site')
const suggested = computed(() => props.state === 'suggested')

const place = computed<Shown | null>(() => {
  switch (props.state) {
    case 'none':
      return null
    case 'street':
      return { pin: JOB_PINS.street, address: 'Earl St, Windsor VIC 3181', reason: 'Approximate: matched the street, not the house', here: '1 earlier job here' }
    case 'town':
      return { pin: JOB_PINS.town, address: 'Windsor VIC 3181', reason: 'Approximate: somewhere in Windsor', here: '1 earlier job here' }
    case 'site':
      return { pin: HEAD_OFFICE.pin!, path: ['Head office', 'Studio B'], address: HEAD_OFFICE.address!, here: HEAD_OFFICE.counts }
    default:
      return { pin: JOB_PINS.exact, address: '27 Earl St, Windsor VIC 3181', here: '1 earlier job here' }
  }
})

const job = computed(() =>
  atSite.value
    ? {
        number: 506,
        title: 'Lens fault on Camera 2',
        meta: 'Tess Marino · Today 2:00 pm',
        call: 'Call Tess',
        body: 'Back focus drifts after about ten minutes on air. Swapped the lens with Camera 1 and the fault stayed with the body.',
      }
    : {
        number: 412,
        title: 'Leaking tap in the laundry',
        meta: 'Priya Raman · Today 9:30 am',
        call: 'Call Priya',
        body: 'The tap over the laundry trough has been dripping since Sunday. The isolation valve under the trough is seized, so the water is off at the meter overnight.',
      },
)
</script>

<template>
  <PhoneShell back="My day">
    <template #title>
      <span class="text-sm font-medium tabular-nums text-secondary">#{{ job.number }}</span>
    </template>
    <template #trailing>
      <IconButton label="More" icon="moreHorizontal" variant="ghost" :tooltip="false" />
    </template>

    <div class="flex flex-col gap-4 p-4">
      <div class="flex flex-col gap-1">
        <h1 class="text-xl font-semibold">{{ job.title }}</h1>
        <p class="text-sm text-secondary">{{ job.meta }}</p>
      </div>

      <section v-if="place" class="flex flex-col gap-3" aria-label="Place">
        <div class="surf-reason-in-words aspect-video overflow-hidden rounded-xl border border-default">
          <MapBox :pins="[place.pin]" :interactive="false" :dead="state === 'failed'" :zoom="place.reason ? null : 15" :label="`Map of ${place.address}`" />
        </div>

        <div class="flex flex-col gap-0.5">
          <p v-if="suggested" class="text-sm text-secondary">Suggested: Priya’s home address</p>
          <p v-if="place.path" class="text-base font-medium"><PlacePath :parts="place.path" /></p>
          <p class="text-base" :class="place.path ? 'text-secondary' : 'font-medium'">{{ place.address }}</p>
          <p v-if="place.reason" class="text-sm text-secondary">{{ place.reason }}</p>
        </div>

        <div class="flex flex-wrap items-center gap-x-5 gap-y-1">
          <Button>Open in Maps</Button>
          <TextAction v-if="suggested">Use for this job</TextAction>
          <TextAction v-else>{{ job.call }}</TextAction>
          <TextAction v-if="suggested" class="ml-auto">Change</TextAction>
          <TextAction v-else-if="place.reason" class="ml-auto">Move pin</TextAction>
        </div>

        <a v-if="!suggested" href="#" class="flex min-h-11 items-center justify-between gap-2 border-t border-default text-sm text-secondary" @click.prevent>
          <span>{{ place.here }}</span>
          <Icon name="chevronRight" size="sm" />
        </a>
      </section>

      <div class="flex flex-col gap-4" :class="place && !suggested ? '' : 'border-t border-default pt-4'">
        <p class="text-base">{{ job.body }}</p>
        <div class="flex flex-col gap-1">
          <p class="text-sm text-secondary">{{ atSite ? 'Kim Doan' : 'Priya Raman' }} · Yesterday 4:12 pm</p>
          <p class="text-base">
            {{ atSite ? 'Booked the studio out from 2. Loaner camera 4 is on the shelf if the body has to come back.' : 'Morning is fine. I’ll leave the side gate open, and the dog will be inside.' }}
          </p>
        </div>
      </div>
    </div>
  </PhoneShell>
</template>

<style scoped>
/* A proposal, not the component: on a card whose address line says why the
   pin is approximate, the chip the map draws for the same thing is put away. */
.surf-reason-in-words :deep([data-testid='location-map-approximate']) {
  display: none;
}
</style>
