/**
 * Development only: boots the LocationMap demo (`dev/location-map.html`).
 * Nothing in the app imports this, and the page isn't a build input, so it
 * stays out of production. No router, no sign-in, no backend.
 */
import '@/assets/main.css'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createI18n } from '@/i18n'
import { useThemeStore } from '@/stores/theme'
import LocationMapDemo from './LocationMapDemo.vue'

const pinia = createPinia()
const app = createApp(LocationMapDemo)
app.use(pinia)
app.use(createI18n(pinia))
const theme = new URLSearchParams(location.search).get('theme')
useThemeStore(pinia).setTheme(theme === 'dark' ? 'dark' : 'light')
app.mount('#app')
