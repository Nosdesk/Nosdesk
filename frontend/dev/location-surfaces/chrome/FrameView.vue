<!--
Development only: one frame in an iframe at its true viewport width (375 or
1280), scaled down only when the column is narrower than the frame.
-->
<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'

const props = defineProps<{ src: string; title: string; width: number; height: number }>()

const box = ref<HTMLElement | null>(null)
const room = ref(props.width)
let observer: ResizeObserver | null = null

onMounted(() => {
  if (!box.value) return
  observer = new ResizeObserver(([entry]) => (room.value = entry.contentRect.width))
  observer.observe(box.value)
})
onBeforeUnmount(() => observer?.disconnect())

const scale = computed(() => Math.min(1, room.value / props.width))
</script>

<template>
  <div ref="box" class="min-w-0" :style="{ maxWidth: `${width}px`, flex: `1 1 ${width}px` }">
    <div class="overflow-hidden rounded-xl border border-strong" :style="{ height: `${Math.round(height * scale) + 2}px` }">
      <iframe
        :src="src"
        :title="title"
        loading="lazy"
        class="block border-0"
        :style="{ width: `${width}px`, height: `${height}px`, transform: `scale(${scale})`, transformOrigin: '0 0' }"
      />
    </div>
  </div>
</template>
