/**
 * Development only: boots the LocationMap demo (`dev/location-map.html`).
 * Nothing in the app imports this, and the page isn't a build input, so it
 * stays out of production. No router, no sign-in, no backend.
 *
 * `?theme=dark`, `?scale=1.5` (text at 150%) and `?tiles=off` (the tile host
 * unreachable) set the page up for a screenshot; the header switches them too.
 */
import '@/assets/main.css'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createI18n } from '@/i18n'
import { watchTextScale } from '@/composables/useTextScale'
import { useThemeStore } from '@/stores/theme'
import LocationMapDemo from './LocationMapDemo.vue'

const q = new URLSearchParams(location.search)
const pinia = createPinia()
const app = createApp(LocationMapDemo)
app.use(pinia)
app.use(createI18n(pinia))
useThemeStore(pinia).setTheme(q.get('theme') === 'dark' ? 'dark' : 'light')
if (q.get('scale') === '1.5') document.documentElement.style.setProperty('--user-text-scale', '1.5')
watchTextScale()
app.mount('#app')
