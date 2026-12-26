<script setup lang="ts">
/**
 * An address pack's notice, word for word, with its web addresses linked.
 * The notice is text from a file beside the pack: nothing in it is read as
 * markup, so it renders through text nodes only.
 */
import { computed } from 'vue'
import { noticeParts } from './mapCredits'

const props = defineProps<{ text: string }>()

const parts = computed(() => noticeParts(props.text))
</script>

<template>
  <template v-for="(part, i) in parts" :key="i">
    <a
      v-if="part.href"
      :href="part.href"
      target="_blank"
      rel="noopener noreferrer"
      class="notice-link"
    >{{ part.text }}</a>
    <template v-else>{{ part.text }}</template>
  </template>
</template>

<style scoped>
/* A long web address breaks only where the line runs out. */
.notice-link {
  text-decoration: underline;
  text-underline-offset: 2px;
  overflow-wrap: anywhere;
}
.notice-link:hover {
  color: var(--color-accent-text);
}
</style>
