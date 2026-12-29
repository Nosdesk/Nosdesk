<script setup lang="ts">
/**
 * One part of the workspace on Home, before it holds anything. At rest it
 * is four lines: its name (the way in), what goes in it, its first act in
 * words, and where existing ones can be brought from. An act that needs a
 * name opens the line it is written on, in the same place; one that does
 * not runs at once. Either way it opens what it made on its own page.
 */
import { nextTick, ref } from 'vue'
import { RouterLink, type RouteLocationRaw } from 'vue-router'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import type { IconName } from '@/components/common/icons'
import { ACTION, LINE } from './ui'

const props = defineProps<{
  title: string
  icon: IconName
  /** The area's own page. */
  to: string
  /** What goes in it, in one line. */
  holds: string
  /** The first act, in words. */
  act: string
  /** When the act needs a name: the line's label, and the button that finishes it. */
  label?: string
  finish?: string
  busy?: boolean
  /** Where existing ones can come from. */
  bring?: { label: string; to: RouteLocationRaw }
}>()
const emit = defineEmits<{ make: [text: string]; press: [] }>()

const open = ref(false)
const text = ref('')
const input = ref<HTMLInputElement | null>(null)

async function start(): Promise<void> {
  if (!props.label) {
    emit('press')
    return
  }
  open.value = true
  await nextTick()
  input.value?.focus()
}
function close(): void {
  if (!text.value.trim()) open.value = false
}
function submitIt(): void {
  if (text.value.trim()) emit('make', text.value.trim())
}
</script>

<template>
  <section class="flex min-w-0 flex-col gap-2" :aria-label="title">
    <h2 class="flex items-center gap-2 text-sm leading-snug font-semibold">
      <Icon :name="icon" size="sm" class="shrink-0 text-tertiary" />
      <RouterLink :to="to" class="rounded-sm text-primary underline-offset-4 hover:underline focus-visible:underline">{{ title }}</RouterLink>
    </h2>
    <div class="flex min-w-0 flex-col gap-1.5 sm:pl-6">
      <p :class="LINE">{{ holds }}</p>
      <!-- The act and the line it opens share one row height: nothing moves. -->
      <div class="flex h-8 items-center">
        <form v-if="open" class="flex w-full min-w-0 items-center gap-2 border-b border-accent" @submit.prevent="submitIt">
          <input
            ref="input"
            v-model="text"
            type="text"
            :placeholder="label"
            :aria-label="label"
            autocomplete="off"
            class="area-write h-8 min-w-0 flex-1 border-0 bg-transparent p-0 text-sm text-primary placeholder-tertiary"
            @blur="close"
            @keydown.esc="((text = ''), (open = false))"
          />
          <Button v-if="text.trim()" type="submit" variant="secondary" size="xs" :loading="busy" class="shrink-0">{{ finish }}</Button>
        </form>
        <button v-else type="button" :class="ACTION" :disabled="busy" @click="start">{{ act }}</button>
      </div>
      <RouterLink v-if="bring" :to="bring.to" :class="ACTION" class="w-fit">{{ bring.label }}</RouterLink>
    </div>
  </section>
</template>

<style scoped>
.area-write {
  caret-color: var(--color-accent);
}
.area-write:focus,
.area-write:focus-visible {
  outline: none;
}
</style>
