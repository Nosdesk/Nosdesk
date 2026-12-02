<!--
Development only: the Location design test page. Every frame of the brief
(02-experience.md, section 15) as its own document in an iframe, so a phone
frame is a real 375 px viewport. The switches at the top reach every frame;
each frame has its own state switcher. The copy on this index is for the
people reviewing and isn't translated.
-->
<script setup lang="ts">
import { reactive, ref } from 'vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import { useThemeStore } from '@/stores/theme'
import FrameView from './chrome/FrameView.vue'
import { DESKTOP, FRAMES, PHONE, frameUrl, surface, type Form, type FrameDef } from './surface'

const themeStore = useThemeStore()
const theme = ref<'light' | 'dark'>(surface.theme)
const tilesOff = ref(surface.tilesOff)
const scale = ref<'1' | '1.5'>(surface.scale === 1.5 ? '1.5' : '1')
const states = reactive<Record<string, string>>(Object.fromEntries(FRAMES.map((f) => [f.id, f.states[0].id])))

function setTheme(value: 'light' | 'dark'): void {
  theme.value = value
  themeStore.setTheme(value)
}

function src(f: FrameDef, form: Form): string {
  return frameUrl({ frame: f.id, state: states[f.id], form, theme: theme.value, tilesOff: tilesOff.value, scale: Number(scale.value) })
}

const size = (f: FrameDef, form: Form) => ({
  width: form === 'phone' ? PHONE.width : DESKTOP.width,
  height: f.height?.[form] ?? (form === 'phone' ? PHONE.height : DESKTOP.height),
})
</script>

<template>
  <main class="flex min-h-screen flex-col bg-app text-primary">
    <header class="sticky top-0 z-10 flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-b border-default bg-surface px-6 py-3">
      <div class="flex flex-col">
        <h1 class="text-sm font-semibold">Location surfaces</h1>
        <p class="text-xs text-secondary">Design test page, round one. Fixtures only; the maps are the merged component on the test tile Worker.</p>
      </div>
      <div class="flex flex-wrap items-center gap-4">
        <SegmentedControl
          :model-value="theme"
          :options="[{ value: 'light', label: 'Light' }, { value: 'dark', label: 'Dark' }]"
          aria-label="Theme"
          size="sm"
          @update:model-value="setTheme"
        />
        <SegmentedControl
          v-model="scale"
          :options="[{ value: '1', label: 'Text 100%' }, { value: '1.5', label: '150%' }]"
          aria-label="Text size"
          size="sm"
        />
        <ToggleSwitch v-model="tilesOff" label="Kill tiles" size="sm" />
      </div>
    </header>

    <div class="flex flex-col gap-10 px-6 py-8">
      <section v-for="f in FRAMES" :id="f.id" :key="f.id" class="flex flex-col gap-4" :aria-labelledby="`${f.id}-title`">
        <div class="flex max-w-3xl flex-col gap-1">
          <h2 :id="`${f.id}-title`" class="text-lg font-semibold">
            <span class="tabular-nums text-tertiary">{{ f.number }}</span> {{ f.title }}
          </h2>
          <p class="text-sm text-secondary">{{ f.brief }}</p>
          <p class="text-xs text-secondary"><span class="font-medium text-primary">Tests</span> {{ f.tests }}</p>
          <p v-if="f.note" class="text-xs text-secondary"><span class="font-medium text-primary">Not the component</span> {{ f.note }}</p>
        </div>

        <div class="flex flex-wrap items-center gap-4">
          <SegmentedControl v-model="states[f.id]" :options="f.states.map((s) => ({ value: s.id, label: s.label }))" :aria-label="`${f.title}: state`" size="sm" />
          <a
            v-for="form in f.forms"
            :key="form"
            :href="src(f, form)"
            target="_blank"
            rel="noopener"
            class="text-xs font-medium text-accent hover:underline"
          >Open the {{ form }} frame on its own</a>
        </div>

        <div class="flex flex-wrap items-start gap-6">
          <FrameView
            v-for="form in f.forms"
            :key="form"
            :src="src(f, form)"
            :title="`${f.title}, ${form}`"
            v-bind="size(f, form)"
          />
        </div>
      </section>
    </div>
  </main>
</template>
