<!--
Development only. Frame 3: the place picker, as a pushed page on a phone
and as a popover from the ticket's Place card on desktop. The card is the
one in 6.1: a 16:9 map that doesn't take gestures, the place as a path,
the address, and two actions said in words.
-->
<script setup lang="ts">
import { computed } from 'vue'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import SidebarCard from '@/components/ticketComponents/SidebarCard.vue'
import DesktopShell from '../chrome/DesktopShell.vue'
import MapBox from '../chrome/MapBox.vue'
import PhoneShell from '../chrome/PhoneShell.vue'
import PlacePath from '../chrome/PlacePath.vue'
import TextAction from '../chrome/TextAction.vue'
import { HEAD_OFFICE } from '../fixtures'
import PickerBody from './PickerBody.vue'

const props = defineProps<{ state: string; form: string }>()

/** The step's one filled button, when it has one. */
const confirm = computed(() => (props.state === 'where' ? 'Use this place' : props.state === 'pin' ? 'Use this spot' : null))
const stepBack = computed(() => props.state === 'where' || props.state === 'pin')
</script>

<template>
  <PhoneShell v-if="form === 'phone'" :back="stepBack ? 'Place' : '#506'" :nav="false">
    <template #title>
      <h1 class="text-base font-semibold">{{ state === 'pin' ? 'Drop a pin' : 'Place' }}</h1>
    </template>
    <template #trailing>
      <Button v-if="confirm" size="sm">{{ confirm }}</Button>
    </template>
    <PickerBody :state="state" phone />
  </PhoneShell>

  <DesktopShell v-else active="tickets" workspace="Lakeside Broadcast">
    <header class="flex min-h-14 items-center gap-2 border-b border-default bg-surface px-6">
      <span class="text-sm font-medium tabular-nums text-secondary">#506</span>
      <h1 class="text-base font-semibold">Lens fault on Camera 2</h1>
    </header>
    <div class="flex min-h-0 flex-1 gap-6 overflow-hidden p-6">
      <div class="flex min-w-0 flex-1 flex-col gap-4">
        <div class="flex flex-col gap-2 rounded-xl border border-default bg-surface p-4">
          <p class="text-xs text-secondary">Tess Marino · Today 10:14 am</p>
          <p class="text-sm">Back focus drifts after about ten minutes on air. Swapped the lens with Camera 1 and the fault stayed with the body.</p>
        </div>
        <div class="flex flex-col gap-2 rounded-xl border border-default bg-surface p-4">
          <p class="text-xs text-secondary">Kim Doan · Today 10:40 am</p>
          <p class="text-sm">Booked the studio out from 2. Loaner camera 4 is on the shelf if the body has to come back.</p>
        </div>
      </div>

      <aside class="relative flex w-80 shrink-0 flex-col gap-4">
        <SidebarCard remove-title="Remove the place">
          <template #header>Place</template>
          <div class="flex flex-col gap-3">
            <div class="aspect-video overflow-hidden rounded-lg border border-default">
              <MapBox :pins="[HEAD_OFFICE.pin!]" :interactive="false" :fallback-foot="false" :zoom="15" label="Map of Head office" />
            </div>
            <div class="flex flex-col gap-0.5">
              <p class="text-sm font-medium"><PlacePath :parts="['Head office', 'Studio B']" /></p>
              <p class="text-xs text-secondary">{{ HEAD_OFFICE.address }}</p>
            </div>
            <div class="flex items-center justify-between gap-3 text-sm">
              <TextAction>Open in Maps</TextAction>
              <TextAction>Change</TextAction>
            </div>
          </div>
        </SidebarCard>

        <!-- The popover, open from Change. 420 px, on the card's right edge. -->
        <div class="absolute right-0 z-10 flex flex-col overflow-hidden rounded-xl border border-default bg-surface shadow-lg" role="dialog" aria-label="Choose a place" :style="{ top: '19.5rem', width: '420px' }">
          <div v-if="stepBack" class="flex items-center justify-between gap-2 border-b border-default px-3 py-2">
            <button type="button" class="flex items-center gap-1 rounded text-sm text-secondary hover:text-primary">
              <Icon name="chevronLeft" size="xs" /> Place
            </button>
            <Button v-if="state === 'where'" size="sm">{{ confirm }}</Button>
          </div>
          <PickerBody :state="state" :phone="false">
            <template #confirm><Button size="sm">{{ confirm }}</Button></template>
          </PickerBody>
        </div>
      </aside>
    </div>
  </DesktopShell>
</template>
