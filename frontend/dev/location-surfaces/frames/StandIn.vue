<!--
Development only. Frame 7: the stand-in, end to end (02-experience.md 7.3
and 7.4, issue #736).

Camera 2 in Studio B fails and goes to the workshop. Loaner camera 4 takes
its place, which is a fact about where it physically is; whether it also
takes the original's holder and groups is a tick, off by default. The swap
is one span, written as one sentence turned to face each reader: the
original, the stand-in and the site. A stand-in that isn't an asset here is
one described line (A11): it has no page, and still shows on the other two.

On desktop the three readers sit side by side and the dialogs are modals.
On a phone they stack in one column, and each dialog is a sheet with its
action in the app bar and every choice a row that pushes a picker.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import Button from '@/components/common/Button.vue'
import Checkbox from '@/components/common/Checkbox.vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import SectionCard from '@/components/common/SectionCard.vue'
import Chips from '../chrome/Chips.vue'
import DesktopShell from '../chrome/DesktopShell.vue'
import PhoneShell from '../chrome/PhoneShell.vue'
import PlacePath from '../chrome/PlacePath.vue'
import TextAction from '../chrome/TextAction.vue'
import TimelineList from '../chrome/TimelineList.vue'
import { STANDIN_TIMELINES, SWAP_HISTORY, type TimelineRow } from '../fixtures'

const props = defineProps<{ state: string; form: string }>()

const phone = computed(() => props.form === 'phone')
const dialog = computed(() => (props.state === 'swap' || props.state === 'describe' ? 'swap' : props.state === 'return' ? 'return' : null))
/** The stand-in is a described item, not an asset. */
const described = computed(() => props.state === 'describe' || props.state === 'described')
const after = computed(() => props.state === 'after' || props.state === 'history')

const deploy = ref(true)
const takeHolder = ref(false)
const returnOriginal = ref(true)
const endStandIn = ref(true)

const RENTAL = 'Rental from Videocraft, serial 88214'
const t506 = { text: '#506', link: true }

interface Reader {
  title: string
  sub: string
  /** An asset's Place block: a sentence and its two places, or one path once it is home. */
  place?: { sentence?: string; rows: Array<{ label: string; path: string[] }>; home: string[]; address: string }
  /** The site's "Stand-ins here" row. */
  here?: { name: string; link: boolean } | null
  /** A described item has neither: it says so. */
  note?: string
  timeline: TimelineRow[]
}

const readers = computed<Reader[]>(() => {
  const [original, standin, site] = STANDIN_TIMELINES
  const rows = (t: (typeof STANDIN_TIMELINES)[number]) => (after.value ? [...t.after, ...t.during] : t.during)
  const camera: Reader = {
    title: original.title,
    sub: original.sub,
    place: {
      sentence: `Away from its usual place since 23 Nov. ${described.value ? 'Rental from Videocraft' : 'Loaner camera 4'} is standing in.`,
      rows: [
        { label: 'Now at', path: ['Workshop', 'Bench'] },
        { label: 'Usually', path: ['Head office', 'Studio B'] },
      ],
      home: ['Head office', 'Studio B'],
      address: '40 Moray St, Southbank',
    },
    timeline: described.value
      ? [{ date: '23 Nov', text: 'Left for repair. Rental from Videocraft standing in', facts: [{ text: 'Studio B → Workshop' }, t506] }, original.during[1]]
      : rows(original),
  }
  const middle: Reader = described.value
    ? {
        title: RENTAL,
        sub: 'Described · not an asset in Nosdesk',
        note: 'It has no page and no timeline of its own. It shows on Camera 2 and on Head office, by this one line.',
        timeline: [],
      }
    : {
        title: standin.title,
        sub: standin.sub,
        place: {
          sentence: 'Standing in for Camera 2 since 23 Nov.',
          rows: [
            { label: 'Now at', path: ['Head office', 'Studio B'] },
            { label: 'Usually', path: ['Workshop', 'Loan shelf'] },
          ],
          home: ['Workshop', 'Loan shelf'],
          address: '5 Bridge St, Port Melbourne',
        },
        timeline: rows(standin),
      }
  const head: Reader = {
    title: site.title,
    sub: site.sub,
    here: after.value ? null : { name: described.value ? RENTAL : 'Loaner camera 4', link: !described.value },
    timeline: described.value
      ? [{ date: '23 Nov', text: 'Camera 2 left for repair. Rental from Videocraft standing in', facts: [{ text: 'Studio B' }, t506] }]
      : rows(site),
  }
  return [camera, middle, head]
})

const histories = [
  { title: 'Head office', sub: 'What has been swapped at this site', rows: SWAP_HISTORY },
  { title: 'Loaner camera 4', sub: 'Where this loaner has been', rows: SWAP_HISTORY.filter((s) => s.standin === 'Loaner camera 4') },
]
const dialogTitle = computed(() => (dialog.value === 'swap' ? 'In repair' : 'Deployed'))
</script>

<template>
  <!-- Phone: each dialog is a sheet, its action in the app bar. -->
  <PhoneShell v-if="phone && dialog" back="Camera 2" :nav="false">
    <template #title>
      <h1 class="min-w-0 truncate text-base font-semibold">Camera 2 to {{ dialogTitle }}</h1>
    </template>
    <template #trailing>
      <Button size="sm">Move</Button>
    </template>

    <div v-if="dialog === 'swap'" class="flex flex-col">
      <ul class="flex flex-col divide-y divide-default border-b border-default">
        <li class="flex flex-col px-4 py-2.5">
          <span class="text-sm text-secondary">Reason</span>
          <span class="text-base">Lens fault</span>
        </li>
        <li v-for="row in [{ label: 'Ticket', value: '#506 Lens fault on Camera 2' }, { label: 'Where is it going?', value: 'Workshop › Bench' }]" :key="row.label">
          <a href="#" class="flex min-h-11 items-center gap-2 px-4 py-2.5" @click.prevent>
            <span class="flex min-w-0 flex-1 flex-col">
              <span class="text-sm text-secondary">{{ row.label }}</span>
              <span class="text-base">{{ row.value }}</span>
            </span>
            <Icon name="chevronRight" size="sm" class="text-tertiary" />
          </a>
        </li>
        <li v-if="!described">
          <a href="#" class="flex min-h-11 items-center gap-2 px-4 py-2.5" @click.prevent>
            <span class="flex min-w-0 flex-1 flex-col">
              <span class="text-sm text-secondary">Stand-in while it’s away</span>
              <span class="text-base">Loaner camera 4</span>
              <span class="text-sm text-secondary">CAM-L04 · In stock · goes to Head office › Studio B</span>
            </span>
            <Icon name="chevronRight" size="sm" class="text-tertiary" />
          </a>
        </li>
        <li v-else class="flex flex-col gap-1.5 px-4 py-2.5">
          <FormInput :model-value="RENTAL" label="" aria-label="Describe the stand-in" />
          <span class="text-sm text-secondary">Stand-in while it’s away, in one line. Goes to Head office › Studio B.</span>
        </li>
      </ul>
      <div class="flex flex-col gap-1 px-4 py-3">
        <template v-if="!described">
          <div class="flex min-h-11 items-center"><Checkbox v-model="deploy" label="Mark Loaner camera 4 as Deployed" /></div>
          <div class="flex min-h-11 items-center"><Checkbox v-model="takeHolder" label="Also give it Camera 2’s primary user and groups" /></div>
        </template>
        <TextAction class="self-start text-base">{{ described ? 'Choose an asset instead' : 'Not in Nosdesk? Describe it instead' }}</TextAction>
      </div>
    </div>

    <div v-else class="flex flex-col gap-1 px-4 py-3">
      <div class="flex min-h-11 items-center"><Checkbox v-model="returnOriginal" label="Return Camera 2 to Head office › Studio B" /></div>
      <div class="flex min-h-11 items-center"><Checkbox v-model="endStandIn" label="End the stand-in: send Loaner camera 4 back to Workshop › Loan shelf" /></div>
      <p class="pt-1 text-sm text-secondary">Untick the second to leave the loaner in Studio B until someone collects it.</p>
    </div>
  </PhoneShell>

  <component :is="phone ? PhoneShell : DesktopShell" v-else v-bind="phone ? { back: 'Assets', nav: 'more', surface: false } : { active: 'assets', workspace: 'Lakeside Broadcast' }">
    <template v-if="phone" #title>
      <h1 class="text-base font-semibold">One stand-in, three pages</h1>
    </template>
    <header v-if="!phone" class="flex min-h-14 shrink-0 items-center gap-3 border-b border-default bg-surface px-6">
      <p class="text-sm text-secondary">One stand-in, seen from three pages</p>
    </header>

    <div class="relative flex min-h-0 flex-1 flex-col" :class="phone ? 'p-4' : 'overflow-y-auto p-6'">
      <!-- Swap history: the Stand-ins chip, one row per span. -->
      <div v-if="state === 'history'" class="flex flex-col gap-6">
        <SectionCard v-for="view in histories" :key="view.title" content-padding="">
          <template #title>{{ view.title }} <span class="font-normal text-secondary">· {{ view.sub }}</span></template>
          <template v-if="!phone" #headerActions>
            <Chips :options="['All', 'Moves', 'Stand-ins', 'Tickets', 'Work']" selected="Stand-ins" label="Timeline" />
          </template>
          <ul v-if="phone" class="flex flex-col divide-y divide-default">
            <li v-for="s in view.rows" :key="s.ticket" class="flex flex-col gap-0.5 px-3 py-2.5">
              <p class="text-base font-medium">{{ s.original }}</p>
              <p class="text-sm">{{ s.standin }} stood in</p>
              <p class="text-sm text-secondary">{{ s.where }} · {{ s.from }} to {{ s.to }} · {{ s.days }} · {{ s.ticket }}</p>
            </li>
          </ul>
          <table v-else class="w-full text-left text-sm">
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

      <!-- The three readers: side by side on desktop, one column on a phone. -->
      <div v-else class="flex gap-6" :class="phone ? 'flex-col' : 'items-start'">
        <div v-for="r in readers" :key="r.title" class="flex min-w-0 flex-1 flex-col" :class="phone ? 'gap-3' : 'gap-4'">
          <div class="flex flex-col">
            <h2 class="text-base font-semibold">{{ r.title }}</h2>
            <p class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ r.sub }}</p>
          </div>

          <SectionCard v-if="r.place">
            <template #title>Place</template>
            <template #headerActions><TextAction class="text-xs">Move</TextAction></template>
            <div v-if="after" class="flex flex-col gap-0.5 text-sm">
              <p class="font-medium"><PlacePath :parts="r.place.home" /></p>
              <p class="text-xs text-secondary">{{ r.place.address }}</p>
            </div>
            <div v-else class="flex flex-col gap-2 text-sm">
              <p class="font-medium">{{ r.place.sentence }}</p>
              <dl class="flex flex-col gap-1">
                <div v-for="p in r.place.rows" :key="p.label" class="flex items-baseline gap-3">
                  <dt class="w-14 shrink-0 text-secondary">{{ p.label }}</dt>
                  <dd class="min-w-0 flex-1"><PlacePath :parts="p.path" /></dd>
                </div>
              </dl>
            </div>
          </SectionCard>

          <SectionCard v-if="r.here !== undefined" content-padding="">
            <template #title>Stand-ins here</template>
            <p v-if="!r.here" class="px-3 py-2 text-sm text-secondary">Nothing is standing in here.</p>
            <div v-else class="flex flex-col gap-0.5 px-3 py-2 text-sm">
              <div class="flex items-baseline justify-between gap-3">
                <a v-if="r.here.link" href="#" class="font-medium hover:underline" @click.prevent>{{ r.here.name }}</a>
                <span v-else class="font-medium">{{ r.here.name }}</span>
                <TextAction class="text-xs">End stand-in</TextAction>
              </div>
              <p class="text-xs text-secondary">for Camera 2 · Studio B · since 23 Nov</p>
            </div>
          </SectionCard>

          <p v-if="r.note" class="text-sm text-secondary">{{ r.note }}</p>

          <SectionCard v-if="r.timeline.length" content-padding="">
            <template #title>Timeline</template>
            <TimelineList :rows="r.timeline" />
          </SectionCard>
        </div>
      </div>

      <!-- Desktop: the transition dialog, with its two new rows. -->
      <div v-if="dialog" class="absolute inset-0 flex items-start justify-center bg-black/40 p-10">
        <div class="flex flex-col rounded-xl border border-default bg-surface shadow-xl" role="dialog" aria-modal="true" aria-labelledby="standin-dialog" :style="{ width: '480px' }">
          <header class="flex items-center justify-between gap-3 border-b border-default px-5 py-3">
            <h2 id="standin-dialog" class="text-base font-semibold">Move Camera 2 to {{ dialogTitle }}</h2>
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
              <FormInput v-if="described" :model-value="RENTAL" size="sm" aria-label="Describe the stand-in" />
              <button v-else type="button" class="flex items-center justify-between gap-2 rounded-lg border border-default bg-surface-alt px-3 py-1.5 text-left">
                <span>Loaner camera 4 <span class="text-secondary">· CAM-L04 · In stock</span></span>
                <Icon name="chevronDown" size="xs" class="text-tertiary" />
              </button>
              <p class="text-secondary">Goes to <PlacePath :parts="['Head office', 'Studio B']" class="text-primary" />, where Camera 2 is now.</p>
              <p v-if="described" class="text-secondary">One line. It shows on Camera 2 and on Head office, and has no page of its own.</p>
              <template v-else>
                <Checkbox v-model="deploy" size="sm" label="Mark Loaner camera 4 as Deployed" />
                <Checkbox v-model="takeHolder" size="sm" label="Also give it Camera 2’s primary user and groups" />
              </template>
              <TextAction class="self-start">{{ described ? 'Choose an asset instead' : 'Not in Nosdesk? Describe it instead' }}</TextAction>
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
  </component>
</template>
