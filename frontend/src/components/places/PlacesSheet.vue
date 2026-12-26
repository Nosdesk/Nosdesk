<!--
The sheet over the map in Places on a phone, at three heights: a peek (Find
and a one-line count), half (a chosen place's summary) and full (the tree).

Only the top 44 px is the grab area, so dragging the list never moves the
sheet and dragging the map never moves it either. Released, the sheet
settles on the nearest height. The grab area is also a button: a tap or
Enter steps to the next height, and the arrow keys raise and lower it.

It reports its settled height so the map can end just under the sheet's
top edge and fit its pins in the part a person can see.
-->
<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

export type SheetDetent = 'peek' | 'half' | 'full'

const props = defineProps<{
  /** The height of the peek, in pixels: enough for Find and one line. */
  peekHeight?: number
  label: string
}>()

const detent = defineModel<SheetDetent>('detent', { required: true })
const emit = defineEmits<{ height: [px: number] }>()

const host = ref<HTMLElement | null>(null)
const hostHeight = ref(0)
const dragHeight = ref<number | null>(null)
let observer: ResizeObserver | null = null
let dragStart: { y: number; height: number; moved: boolean } | null = null

const ORDER: SheetDetent[] = ['peek', 'half', 'full']

function heightOf(d: SheetDetent): number {
  const full = hostHeight.value
  if (d === 'peek') return Math.min(props.peekHeight ?? 116, full)
  if (d === 'half') return Math.round(full * 0.56)
  // Full leaves a strip of map, so the sheet still reads as a sheet.
  return Math.max(0, full - 12)
}

const settled = computed(() => heightOf(detent.value))
const height = computed(() => dragHeight.value ?? settled.value)

watch(settled, (px) => emit('height', px), { immediate: true })

onMounted(() => {
  const parent = host.value?.parentElement
  if (!parent) return
  hostHeight.value = parent.clientHeight
  observer = new ResizeObserver(() => {
    hostHeight.value = parent.clientHeight
  })
  observer.observe(parent)
})
onBeforeUnmount(() => observer?.disconnect())

function onDown(event: PointerEvent): void {
  // A touch drag ends with no click, so the flag from the last one is spent here.
  justDragged = false
  dragStart = { y: event.clientY, height: settled.value, moved: false }
  ;(event.currentTarget as HTMLElement).setPointerCapture?.(event.pointerId)
}

function onMove(event: PointerEvent): void {
  if (!dragStart) return
  const delta = dragStart.y - event.clientY
  if (Math.abs(delta) > 4) dragStart.moved = true
  if (!dragStart.moved) return
  dragHeight.value = Math.max(heightOf('peek'), Math.min(heightOf('full'), dragStart.height + delta))
}

function onUp(): void {
  if (!dragStart) return
  const moved = dragStart.moved
  const at = dragHeight.value
  dragStart = null
  dragHeight.value = null
  if (!moved || at === null) return
  // The nearest height to where it was let go.
  let best: SheetDetent = detent.value
  let gap = Infinity
  for (const d of ORDER) {
    const distance = Math.abs(heightOf(d) - at)
    if (distance < gap) {
      gap = distance
      best = d
    }
  }
  justDragged = true
  detent.value = best
}

let justDragged = false
/** A tap or Enter: up a height, and from full back to the peek. */
function step(): void {
  if (justDragged) {
    justDragged = false
    return
  }
  detent.value = ORDER[(ORDER.indexOf(detent.value) + 1) % ORDER.length]
}

function onKey(event: KeyboardEvent): void {
  const i = ORDER.indexOf(detent.value)
  if (event.key === 'ArrowUp' && i < ORDER.length - 1) detent.value = ORDER[i + 1]
  else if (event.key === 'ArrowDown' && i > 0) detent.value = ORDER[i - 1]
  else return
  event.preventDefault()
}
</script>

<template>
  <section
    ref="host"
    class="absolute inset-x-0 bottom-0 z-10 flex flex-col rounded-t-2xl border-t border-default bg-surface shadow-[0_-4px_16px_rgb(0_0_0/0.08)]"
    :class="dragHeight === null ? 'transition-[height] duration-200 ease-out motion-reduce:transition-none' : ''"
    :style="{ height: `${height}px` }"
    :aria-label="label"
    :data-detent="detent"
    data-testid="places-sheet"
  >
    <div class="relative flex h-6 shrink-0 items-center justify-center">
      <button
        type="button"
        class="absolute inset-x-0 -top-2.5 flex h-11 touch-none items-center justify-center rounded-t-2xl outline-none focus-visible:ring-2 focus-visible:ring-accent"
        :aria-label="$t('places-sheet-resize')"
        @pointerdown="onDown"
        @pointermove="onMove"
        @pointerup="onUp"
        @pointercancel="onUp"
        @click="step"
        @keydown="onKey"
      >
        <span class="h-1 w-9 rounded-full bg-surface-hover" aria-hidden="true" />
      </button>
      <!-- Beside the grab area, never a row of its own. -->
      <div class="absolute right-2 top-0.5 z-10 flex items-center"><slot name="trailing" /></div>
    </div>
    <div class="flex min-h-0 flex-1 flex-col"><slot /></div>
  </section>
</template>
