/**
 * Development only: boots the Location design test page
 * (`dev/location-surfaces.html`). With `?frame=` it draws that one frame as
 * its own document, so a phone frame really is 375 px wide and the app's
 * breakpoints behave; without it, the index that holds every frame in an
 * iframe. Nothing in the app imports this and the page isn't a build input.
 * No router, no sign-in, no backend: every word and number is a fixture.
 */
import '@/assets/main.css'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createI18n } from '@/i18n'
import { useThemeStore } from '@/stores/theme'
import FrameHost from './FrameHost.vue'
import SurfacesIndex from './SurfacesIndex.vue'
import { surface } from './surface'

const pinia = createPinia()
const app = createApp(surface.frame ? FrameHost : SurfacesIndex)
app.use(pinia)
app.use(createI18n(pinia))
useThemeStore(pinia).setTheme(surface.theme)
if (surface.scale !== 1) document.documentElement.style.setProperty('--text-scale', String(surface.scale))
app.mount('#app')
