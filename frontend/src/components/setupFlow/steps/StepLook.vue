<!--
Look: follow the device, or the default light or dark theme, drawn with the
same preview cards as Settings > Appearance. Applies on the tap and is kept on
the person's account. Every other theme, accents and text size stay in
Settings.
-->
<script setup lang="ts">
import { computed } from 'vue'
import { useAuthStore } from '@/stores/auth'
import { useThemeStore } from '@/stores/theme'
import { getTheme } from '@/themes'
import ThemeCard from '@/components/settings/ThemeCard.vue'

const authStore = useAuthStore()
const themeStore = useThemeStore()

const light = computed(() => getTheme('light'))
const dark = computed(() => getTheme('dark'))
const current = computed(() => themeStore.currentTheme)

async function choose(id: string) {
  if (current.value === id) return
  themeStore.setTheme(id)
  const uuid = authStore.user?.uuid
  if (uuid) await themeStore.syncThemeToBackend(uuid)
}
</script>

<template>
  <div class="grid grid-cols-3 gap-3">
    <ThemeCard :is-system="true" :selected="current === 'system'" :disabled="themeStore.isSyncing" @select="choose('system')" />
    <ThemeCard v-if="light" :theme="light" :selected="current === 'light'" :disabled="themeStore.isSyncing" @select="choose('light')" />
    <ThemeCard v-if="dark" :theme="dark" :selected="current === 'dark'" :disabled="themeStore.isSyncing" @select="choose('dark')" />
  </div>
</template>
