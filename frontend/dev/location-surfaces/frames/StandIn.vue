<!--
Development only. Frame 7: the stand-in, end to end (02-experience.md 7.3
and 7.4, issue #736).

Camera 2 in Studio B fails and goes to the workshop. Loaner camera 4 takes
its place, which is a fact about where it physically is; whether it also
takes the original's holder and groups is a tick, off by default. The swap
is one span, written as one sentence turned to face each reader: the
original, the stand-in and the site.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/common/Button.vue'
import Checkbox from '@/components/common/Checkbox.vue'
import Icon from '@/components/common/Icon.vue'
import SectionCard from '@/components/common/SectionCard.vue'
import Chips from '../chrome/Chips.vue'
import DesktopShell from '../chrome/DesktopShell.vue'
import PlacePath from '../chrome/PlacePath.vue'
import TextAction from '../chrome/TextAction.vue'
import TimelineList from '../chrome/TimelineList.vue'
import { STANDIN_TIMELINES, SWAP_HISTORY } from '../fixtures'

const props = defineProps<{ state: string }>()

const dialog = computed(() => (props.state === 'swap' ? 'swap' : props.state === 'return' ? 'return' : null))
const after = computed(() => props.state === 'after' || props.state === 'history')

const deploy = ref(true)
const takeHolder = ref(false)
const returnOriginal = ref(true)
const endStandIn = ref(true)

/** Each reader's Place block during the stand-in: label and place. */
const PLACES: Array<Array<{ label: string; path: string[] }>> = [
  [
    { label: 'Now at', path: ['Workshop', 'Bench'] },
    { label: 'Usually', path: ['Head office', 'Studio B'] },
  ],
  [
    { label: 'Now at', path: ['Head office', 'Studio B'] },
    { label: 'Usually', path: ['Workshop', 'Loan shelf'] },
  ],
]
const SENTENCES = ['Away from its usual place since 23 Nov. Loaner camera 4 is standing in.', 'Standing in for Camera 2 since 23 Nov.']
const HOME = [['Head office', 'Studio B'], ['Workshop', 'Loan shelf']]

const loanerHistory = SWAP_HISTORY.filter((s) => s.standin === 'Loaner camera 4')
</script>

<template>
  <DesktopShell active="assets" workspace="iBase Broadcast Systems">
    <header class="flex min-h-14 shrink-0 items-center gap-3 border-b border-default bg-surface px-6">
      <p class="text-sm text-secondary">One stand-in, seen from three pages</p>
    </header>

    <div class="relative flex min-h-0 flex-1 flex-col overflow-y-auto p-6">
      <!-- Swap history: the Stand-ins chip, one row per span. -->
      <div v-if="state === 'history'" class="flex flex-col gap-6">
        <SectionCard v-for="(view, vi) in [{ title: 'Head office', sub: 'What has been swapped at this site', rows: SWAP_HISTORY }, { title: 'Loaner camera 4', sub: 'Where this loaner has been', rows: loanerHistory }]" :key="vi" content-padding="">
          <template #title>{{ view.title }} <span class="font-normal text-secondary">· {{ view.sub }}</span></template>
          <template #headerActions>
            <Chips :options="['All', 'Moves', 'Stand-ins', 'Tickets', 'Work']" selected="Stand-ins" label="Timeline" />
          </template>
          <table class="w-full text-left text-sm">
            <thead>
              <tr class="border-b border-default text-xs text-secondary">
                <th v-for="h in ['Original', 'Stand-in', 'Where', 'From', 'To', 'Days', 'Ticket']" :key="h" scope="col" class="px-3 py-1.5 font-medium">{{ h }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="s in view.rows" :key="s.ticket" class="border-b border-default last:border-b-0">
                <td class="px-3 py-2 font-medium">{{ s.original }}</td>
                <td class="px-3 py-2">{{ s.standin }}</td>
                <td class="px-3 py-2 text-secondary">{{ s.where }}</td>
                <td class="px-3 py-2 tabular-nums text-secondary">{{ s.from }}</td>
                <td class="px-3 py-2 tabular-nums text-secondary">{{ s.to }}</td>
                <td class="px-3 py-2 tabular-nums text-secondary">{{ s.days }}</td>
                <td class="px-3 py-2 tabular-nums"><a href="#" class="underline decoration-strong underline-offset-2" @click.prevent>{{ s.ticket }}</a></td>
              </tr>
            </tbody>
          </table>
        </SectionCard>
      </div>

      <!-- The three readers, side by side. -->
      <div v-else class="flex items-start gap-6">
        <div v-for="(tl, i) in STANDIN_TIMELINES" :key="tl.title" class="flex min-w-0 flex-1 flex-col gap-4">
          <div class="flex flex-col">
            <h2 class="text-base font-semibold">{{ tl.title }}</h2>
            <p class="text-xs text-secondary">{{ tl.sub }}</p>
          </div>

          <SectionCard v-if="i < 2">
            <template #title>Place</template>
            <template #headerActions><TextAction class="text-xs">Move</TextAction></template>
            <div v-if="after" class="flex flex-col gap-0.5 text-sm">
              <p class="font-medium"><PlacePath :parts="HOME[i]" /></p>
              <p class="text-xs text-secondary">{{ i === 0 ? '40 Moray St, Southbank' : '5 Bridge St, Port Melbourne' }}</p>
            </div>
            <div v-else class="flex flex-col gap-2 text-sm">
              <p class="font-medium">{{ SENTENCES[i] }}</p>
              <dl class="flex flex-col gap-1">
                <div v-for="p in PLACES[i]" :key="p.label" class="flex items-baseline gap-3">
                  <dt class="w-14 shrink-0 text-secondary">{{ p.label }}</dt>
                  <dd class="min-w-0 flex-1"><PlacePath :parts="p.path" /></dd>
                </div>
              </dl>
            </div>
          </SectionCard>

          <SectionCard v-else content-padding="">
            <template #title>Stand-ins here</template>
            <p v-if="after" class="px-3 py-2 text-sm text-secondary">Nothing is standing in here.</p>
            <div v-else class="flex flex-col gap-0.5 px-3 py-2 text-sm">
              <div class="flex items-baseline justify-between gap-3">
                <a href="#" class="font-medium hover:underline" @click.prevent>Loaner camera 4</a>
                <TextAction class="text-xs">End stand-in</TextAction>
              </div>
              <p class="text-xs text-secondary">for Camera 2 · Studio B · since 23 Nov</p>
            </div>
          </SectionCard>

          <SectionCard content-padding="">
            <template #title>Timeline</template>
            <TimelineList :rows="after ? [...tl.after, ...tl.during] : tl.during" />
          </SectionCard>
        </div>
      </div>

      <!-- The transition dialog, with its two new rows. -->
      <div v-if="dialog" class="absolute inset-0 flex items-start justify-center bg-black/40 p-10">
        <div class="flex flex-col rounded-xl border border-default bg-surface shadow-xl" role="dialog" aria-modal="true" aria-labelledby="standin-dialog" :style="{ width: '480px' }">
          <header class="flex items-center justify-between gap-3 border-b border-default px-5 py-3">
            <h2 id="standin-dialog" class="text-base font-semibold">Move Camera 2 to {{ dialog === 'swap' ? 'In repair' : 'Deployed' }}</h2>
            <Icon name="close" size="sm" class="text-secondary" />
          </header>

          <div v-if="dialog === 'swap'" class="flex flex-col gap-4 px-5 py-4 text-sm">
            <div class="flex items-baseline gap-3">
              <span class="w-16 shrink-0 text-secondary">Reason</span>
              <span class="flex-1 rounded-lg border border-default bg-surface-alt px-3 py-1.5">Lens fault</span>
            </div>
            <div class="flex items-baseline gap-3">
              <span class="w-16 shrink-0 text-secondary">Ticket</span>
              <span class="flex-1 px-3">#506 Lens fault on Camera 2</span>
            </div>

            <div class="flex flex-col gap-1.5 border-t border-default pt-4">
              <h3 class="font-medium">Where is it going?</h3>
              <button type="button" class="flex items-center justify-between gap-2 rounded-lg border border-default bg-surface-alt px-3 py-1.5 text-left">
                <PlacePath :parts="['Workshop', 'Bench']" />
                <Icon name="chevronDown" size="xs" class="text-tertiary" />
              </button>
            </div>

            <div class="flex flex-col gap-1.5">
              <h3 class="font-medium">Stand-in while it’s away</h3>
              <button type="button" class="flex items-center justify-between gap-2 rounded-lg border border-default bg-surface-alt px-3 py-1.5 text-left">
                <span>Loaner camera 4 <span class="text-secondary">· CAM-L04 · In stock</span></span>
                <Icon name="chevronDown" size="xs" class="text-tertiary" />
              </button>
              <p class="text-secondary">Goes to <PlacePath :parts="['Head office', 'Studio B']" class="text-primary" />, where Camera 2 is now.</p>
              <Checkbox v-model="deploy" size="sm" label="Mark Loaner camera 4 as Deployed" />
              <Checkbox v-model="takeHolder" size="sm" label="Also give it Camera 2’s primary user and groups" />
              <TextAction class="self-start">Not in Nosdesk? Describe it instead</TextAction>
            </div>
          </div>

          <div v-else class="flex flex-col gap-3 px-5 py-4 text-sm">
            <Checkbox v-model="returnOriginal" size="sm" label="Return Camera 2 to Head office › Studio B" />
            <Checkbox v-model="endStandIn" size="sm" label="End the stand-in: send Loaner camera 4 back to Workshop › Loan shelf" />
            <p class="text-xs text-secondary">Untick the second to leave the loaner in Studio B until someone collects it.</p>
          </div>

          <footer class="flex justify-end gap-2 border-t border-default px-5 py-3">
            <Button variant="secondary" size="sm">Cancel</Button>
            <Button size="sm">Move</Button>
          </footer>
        </div>
      </div>
    </div>
  </DesktopShell>
</template>
