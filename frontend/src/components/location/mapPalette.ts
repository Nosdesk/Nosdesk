/**
 * The map's colours, from the active theme.
 *
 * The base light and dark themes use the tile host's own `light` and `dark`
 * palettes, which were tuned by hand and are shared by every instance's
 * cache. Any other theme gets twelve colours derived from its tokens, mixed
 * from the surface towards the theme's text and status colours, so a map in
 * Nord looks like Nord. Motorways take the theme's accent, muted; pins keep
 * it at full strength, so a pin never blends into a road.
 */
import type { Theme } from '@/themes'
import { parseColour, toHex, type Rgb } from '@/themes/utils/readable'
import { paletteFromColours, type PaletteText } from '@nosdesk/core/utils/mapTiles'

const mix = (a: Rgb, b: Rgb, t: number): Rgb => a.map((v, i) => v + (b[i] - v) * t) as Rgb

export function mapPalette(theme: Theme): PaletteText {
  const named = theme.meta.isDark ? 'dark' : 'light'
  if (theme.meta.id === 'light' || theme.meta.id === 'dark') return theme.meta.id
  try {
    const c = theme.colors
    const surface = parseColour(c.surface)
    const read = (colour: string) => parseColour(colour, surface)
    const app = read(c.app)
    const primary = read(c.primary)
    const accent = read(c.accent)
    const info = read(c.info)
    const success = read(c.success)
    // In the tile host's order: land, water, park, building, road, casing,
    // major, motorway, rail, text, place, halo.
    const colours: Rgb[] = theme.meta.isDark
      ? [
          surface,
          mix(surface, info, 0.25),
          mix(surface, success, 0.15),
          mix(surface, primary, 0.06),
          mix(surface, primary, 0.12),
          app,
          mix(surface, primary, 0.25),
          mix(surface, accent, 0.6),
          read(c.strong),
          read(c.secondary),
          primary,
          app,
        ]
      : [
          app,
          mix(surface, info, 0.3),
          mix(surface, success, 0.2),
          mix(app, primary, 0.08),
          surface,
          read(c.strong),
          mix(surface, read(c.warning), 0.45),
          mix(surface, accent, 0.55),
          mix(app, primary, 0.3),
          read(c.secondary),
          primary,
          surface,
        ]
    return paletteFromColours(colours.map(toHex)) ?? named
  } catch {
    return named
  }
}
