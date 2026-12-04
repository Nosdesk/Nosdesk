<!--
Development only. Frame 2: My day on a phone (02-experience.md 8.1).

Rows keep two lines: the title, then time, size, town and requester. Only
the next job has a third line, with its street and the page's one filled
button, so the extra line is itself the signal for "next". A job with no
place shows no town and nothing nags for one. The map toggle lives in the
header's trailing slot; on the map each job is a pin with its place in the
day's order, which is an order and not a route.
-->
<script setup lang="ts">
import { computed } from 'vue'
import Button from '@/components/common/Button.vue'
import IconButton from '@/components/common/IconButton.vue'
import MapBox from '../chrome/MapBox.vue'
import PhoneShell from '../chrome/PhoneShell.vue'
import { JOBS, type Job } from '../fixtures'

const props = defineProps<{ state: string }>()

const onMap = computed(() => props.state === 'map')
const today = JOBS.filter((j) => j.day === 'Today')
const tomorrow = JOBS.filter((j) => j.day === 'Tomorrow')
const next = today[0]

/** A job's number on the map: its place among the day's placed jobs. */
const order = new Map(today.filter((j) => j.pin).map((j, i) => [j.id, i + 1]))
const pins = today.filter((j) => j.pin).map((j) => ({ ...j.pin!, order: order.get(j.id) }))

const week = [
  { d: 'M', n: 30 }, { d: 'T', n: 1 }, { d: 'W', n: 2 }, { d: 'T', n: 3 }, { d: 'F', n: 4 }, { d: 'S', n: 5 }, { d: 'S', n: 6 },
]

const facts = (j: Job) => [j.time, j.size, j.town, j.short].filter(Boolean).join(' · ')
</script>

<template>
  <PhoneShell nav="day">
    <template #title>
      <h1 class="text-base font-semibold">Wednesday 2 December</h1>
    </template>
    <template #trailing>
      <IconButton
        :label="onMap ? 'Show the day as a list' : 'Show the day on a map'"
        :icon="onMap ? 'list' : 'mapPin'"
        variant="ghost"
        :tooltip="false"
      />
    </template>

    <div v-if="onMap" class="min-h-0 flex-1">
      <MapBox :pins="pins" :cooperative="false" :inset-bottom="16" label="Today’s jobs, numbered in the day’s order" />
    </div>

    <div class="flex flex-col" :class="onMap ? 'relative z-10 -mt-4 shrink-0 rounded-t-2xl border-t border-default bg-surface pt-2' : 'gap-2 py-3'">
      <span v-if="onMap" class="h-1 w-9 self-center rounded-full bg-surface-hover" aria-hidden="true" />
      <ol v-else class="flex px-2" aria-label="Week">
        <li v-for="(w, i) in week" :key="i" class="flex flex-1 flex-col items-center gap-0.5 rounded-lg py-1.5" :class="w.n === 2 ? 'bg-surface-alt' : ''" :aria-current="w.n === 2 ? 'date' : undefined">
          <span class="text-sm text-secondary">{{ w.d }}</span>
          <span class="text-base tabular-nums" :class="w.n === 2 ? 'font-semibold' : ''">{{ w.n }}</span>
        </li>
      </ol>

      <section class="flex flex-col" aria-labelledby="day-today">
        <div class="flex items-baseline justify-between gap-2 px-4 py-2">
          <h2 id="day-today" class="text-sm font-semibold">Today</h2>
          <p class="text-sm text-secondary">4 jobs, 5 h</p>
        </div>
        <ul class="flex flex-col divide-y divide-default border-y border-default">
          <li v-for="j in today" :key="j.id" class="flex gap-3 px-4 py-2.5">
            <span v-if="onMap" class="w-4 shrink-0 text-base font-semibold tabular-nums leading-6" :aria-label="order.has(j.id) ? `Pin ${order.get(j.id)}` : undefined">{{ order.get(j.id) }}</span>
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
              <p class="truncate text-base font-medium leading-6">{{ j.title }}</p>
              <p class="text-sm text-secondary">{{ facts(j) }}</p>
              <div v-if="j.id === next.id" class="flex items-center justify-between gap-3 pt-1.5">
                <p class="text-base">{{ j.street }}</p>
                <Button size="sm">Open in Maps</Button>
              </div>
            </div>
          </li>
        </ul>
      </section>

      <section v-if="!onMap" class="flex flex-col" aria-labelledby="day-tomorrow">
        <div class="flex items-baseline justify-between gap-2 px-4 py-2">
          <h2 id="day-tomorrow" class="text-sm font-semibold">Tomorrow</h2>
          <p class="text-sm text-secondary">2 jobs, 4 h</p>
        </div>
        <ul class="flex flex-col divide-y divide-default border-y border-default">
          <li v-for="j in tomorrow" :key="j.id" class="flex flex-col gap-0.5 px-4 py-2.5">
            <p class="truncate text-base font-medium leading-6">{{ j.title }}</p>
            <p class="text-sm text-secondary">{{ facts(j) }}</p>
          </li>
        </ul>
      </section>
    </div>
  </PhoneShell>
</template>
