<!--
Development only: the place picker's contents (02-experience.md 6.3), the
same in a pushed page on a phone and a 420 px popover on desktop.

Order: the requester's own addresses, then their client's sites, then what this agent
used recently, then the pin. On a phone a row is two lines at 44 px; on
desktop the name and its detail share a line on two fixed columns.
-->
<script setup lang="ts">
import { computed } from 'vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import MapBox from '../chrome/MapBox.vue'
import TextAction from '../chrome/TextAction.vue'

const props = defineProps<{ state: string; phone: boolean }>()

interface Row {
  name: string
  detail?: string
  /** Indent, for a location inside a level. */
  level?: number
  chosen?: boolean
  /** An action said in words, not a place. */
  action?: boolean
}
interface Group {
  heading?: string
  rows: Row[]
}

const QUERIES: Record<string, string> = {
  find: 'stu',
  candidates: '3/12 raleigh st windsor',
  declined: 'po box 412 prahran',
}
const query = computed(() => QUERIES[props.state] ?? '')

const pinRow: Row = { name: 'Drop a pin on the map', action: true }

const groups = computed<Group[]>(() => {
  switch (props.state) {
    case 'find':
      return [
        {
          rows: [
            { name: 'Studio A', detail: 'Head office › Level 1' },
            { name: 'Studio B', detail: 'Head office › Level 1' },
          ],
        },
        { rows: [{ name: 'Search addresses for “stu”', action: true }] },
      ]
    case 'candidates':
      return [
        {
          heading: 'Addresses',
          rows: [
            { name: '3/12 Raleigh St, Windsor VIC 3181', detail: 'House' },
            { name: 'Raleigh St, Windsor VIC 3181', detail: 'Street only, approximate' },
            { name: 'Windsor VIC 3181', detail: 'Town only, approximate' },
          ],
        },
        { rows: [pinRow] },
      ]
    case 'declined':
      return [{ rows: [pinRow] }]
    case 'where':
      return [
        {
          heading: 'Where at Head office?',
          rows: [
            { name: 'Anywhere at Head office', chosen: true },
            { name: 'Level 1' },
            { name: 'Reception', level: 1 },
            { name: 'Studio A', level: 1 },
            { name: 'Studio B', level: 1 },
            { name: 'Level 2' },
            { name: 'Control room', level: 1 },
            { name: 'Edit suites', level: 1 },
            { name: 'Rack room' },
          ],
        },
      ]
    default:
      return [
        {
          heading: 'For Tess Marino',
          rows: [
            { name: 'Home', detail: '9 Raleigh St, Windsor' },
            { name: 'Work', detail: 'Northbank College › City campus' },
          ],
        },
        {
          heading: 'Northbank College',
          rows: [
            { name: 'City campus', detail: '12 Kavanagh St, Southbank' },
            { name: 'Media annexe', detail: '88 Dodds St, Southbank' },
          ],
        },
        { heading: 'Recent', rows: [{ name: 'Studio B', detail: 'Head office › Level 1' }] },
        { rows: [pinRow] },
      ]
  }
})

/** Candidates and "Where at" put the detail under the name on every width:
 *  an address is too long to share a line with its precision. */
const stacked = computed(() => props.phone || props.state === 'candidates')
</script>

<template>
  <div v-if="state === 'pin'" class="flex min-h-0 flex-1 flex-col">
    <div :class="phone ? 'min-h-0 flex-1' : 'shrink-0'" :style="phone ? undefined : { height: '18rem' }">
      <MapBox center-pin :center="{ lat: -37.8561, lon: 144.9921 }" :zoom="16" :cooperative="false" label="Move the map to set the spot" />
    </div>
    <div class="flex items-center justify-between gap-3 border-t border-default bg-surface" :class="phone ? 'px-4 py-3' : 'px-3 py-2.5'">
      <div class="flex min-w-0 flex-col">
        <p class="font-medium" :class="phone ? 'text-base' : 'text-sm'">Near 9 Raleigh St, Windsor</p>
        <p class="text-secondary" :class="phone ? 'text-sm' : 'text-xs'">Move the map to set the spot</p>
      </div>
      <TextAction v-if="phone" class="text-sm">Use where I am</TextAction>
      <slot v-else name="confirm" />
    </div>
  </div>

  <div v-else class="flex flex-col" :class="phone ? 'gap-2 p-4' : 'gap-1.5 p-3'">
    <FormInput v-if="state !== 'where'" :model-value="query" placeholder="Find a place or address" size="sm" aria-label="Find a place or address" />

    <p v-if="state === 'declined'" class="pt-2" :class="phone ? 'text-base' : 'text-sm'">PO boxes can’t be placed on a map.</p>

    <div v-for="(g, gi) in groups" :key="gi" class="flex flex-col" :class="g.heading ? 'pt-2' : gi > 0 ? 'border-t border-default pt-1.5' : 'pt-1'">
      <div v-if="g.heading" class="flex items-center justify-between gap-2">
        <h2 class="font-medium text-secondary" :class="phone ? 'text-sm' : 'text-xs'">{{ g.heading }}</h2>
      </div>
      <ul class="flex flex-col">
        <li v-for="r in g.rows" :key="r.name">
          <button
            type="button"
            class="flex w-full rounded-md text-left hover:bg-surface-alt"
            :class="[
              stacked ? 'flex-col justify-center' : 'items-baseline gap-3',
              phone ? 'min-h-11 py-1.5' : 'py-1.5',
            ]"
            :style="r.level ? { paddingLeft: `${r.level}rem` } : undefined"
            :aria-pressed="r.chosen"
          >
            <span
              class="flex items-center gap-2"
              :class="[
                phone ? 'text-base' : 'text-sm',
                r.action ? 'font-medium text-accent' : r.chosen ? 'font-medium' : '',
                stacked || !r.detail ? 'min-w-0' : 'w-28 shrink-0',
              ]"
            >
              {{ r.name }}
              <Icon v-if="r.chosen" name="check" size="xs" label="Chosen" />
            </span>
            <span v-if="r.detail" class="min-w-0 text-secondary" :class="phone ? 'text-sm' : stacked ? 'text-xs' : 'truncate text-sm'">{{ r.detail }}</span>
          </button>
        </li>
      </ul>
    </div>
  </div>
</template>
