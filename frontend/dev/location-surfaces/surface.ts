/**
 * What the page was asked to show, read once from the address, and the list
 * of frames the index and the host share.
 */
import { SPIKE_TILE_SOURCE, type TileSource } from '@nosdesk/core/utils/mapTiles'

const q = new URLSearchParams(location.search)

export type Form = 'phone' | 'desktop'

export const surface = {
  frame: q.get('frame'),
  state: q.get('state'),
  form: (q.get('form') === 'desktop' ? 'desktop' : 'phone') as Form,
  theme: (q.get('theme') === 'dark' ? 'dark' : 'light') as 'light' | 'dark',
  tilesOff: q.get('tiles') === 'off',
  scale: q.get('scale') === '1.5' ? 1.5 : 1,
}

/** A host that can't resolve (`.invalid` never does): the tile host is down. */
export const DEAD_TILE_SOURCE: TileSource = { scheme: 'spike', base: 'https://tiles.example.invalid' }

/** Where every map on the page gets its tiles: the public test Worker, or
 *  nowhere once "Kill tiles" is on. */
export const tileSource: TileSource = surface.tilesOff ? DEAD_TILE_SOURCE : SPIKE_TILE_SOURCE

export interface FrameState {
  id: string
  label: string
}

export interface FrameDef {
  id: string
  number: number
  title: string
  /** What the frame is for, in a sentence. */
  brief: string
  /** The decisions it tests, by their numbers in 03-decisions.md. */
  tests: string
  forms: Form[]
  states: FrameState[]
  /** Anything on the frame that isn't the merged component or a decision. */
  note?: string
  /** A taller document than the default, in pixels, per form. */
  height?: Partial<Record<Form, number>>
}

export const PHONE = { width: 375, height: 740 }
export const DESKTOP = { width: 1280, height: 800 }

export const FRAMES: FrameDef[] = [
  {
    id: 'job',
    number: 1,
    title: 'The job on a phone',
    brief:
      'A field tech at the door. Under the title: where it is, how sure the pin is, and one filled button. Sets the map card, the address line and the Approximate wording for every other surface.',
    tests: 'E3 suggested and copied on a tap, E16 Open in Maps, M1 pin colour, M7 null precision, A7 a copy on the ticket',
    forms: ['phone'],
    states: [
      { id: 'exact', label: 'Exact' },
      { id: 'street', label: 'Approximate, street' },
      { id: 'town', label: 'Approximate, town' },
      { id: 'suggested', label: 'Suggested, not set' },
      { id: 'none', label: 'No place' },
      { id: 'failed', label: 'Tiles failed' },
      { id: 'site', label: 'At a site' },
    ],
    note: 'The reason is said in words beside the address, so the chip the map component draws over a lone approximate pin is hidden on this card. That is a proposal: the component still draws it.',
  },
  {
    id: 'day',
    number: 2,
    title: 'My day on a phone',
    brief:
      'Four jobs. The next one carries its street address and the Maps button, two carry a town, one has no place and says nothing about it. The toggle in the header swaps the list for the day on a map.',
    tests: 'E11 numbered pins in day order, no routing; E3 an unset suggestion shows no town',
    forms: ['phone'],
    states: [
      { id: 'list', label: 'List' },
      { id: 'map', label: 'Map' },
    ],
  },
  {
    id: 'picker',
    number: 3,
    title: 'The place picker',
    brief:
      'One component: a pushed page on a phone, a 420 px popover on desktop. The likely answer is at the top; typing filters names; address search is explicit and says how close each match is.',
    tests: 'E3 the requester’s addresses first, E13 a location is never forced, E18 Use where I am, G3 country fallback, A2 words',
    forms: ['phone', 'desktop'],
    states: [
      { id: 'suggest', label: 'Suggestions' },
      { id: 'find', label: 'Find names' },
      { id: 'candidates', label: 'Address candidates' },
      { id: 'declined', label: 'Declined' },
      { id: 'where', label: 'Where at a site' },
      { id: 'pin', label: 'Drop a pin' },
    ],
  },
  {
    id: 'places',
    number: 4,
    title: 'Places, desktop',
    brief:
      'The tree beside the map. Levels appear when the data has them: a sole trader gets Jobs and no tree, an MSP gets clients. Nobody is asked which they are.',
    tests: 'E2 structure, E5 Jobs as a second segment, E10 a site with no fixed address, E17 clusters, M1 accent is selected only, M3 cooperative off',
    forms: ['desktop'],
    states: [
      { id: 'sole', label: 'Sole trader' },
      { id: 'org', label: 'One organisation' },
      { id: 'msp', label: 'MSP, four clients' },
      { id: 'broadcast', label: 'Lakeside, a stand-in' },
      { id: 'selected', label: 'Site selected' },
      { id: 'dense', label: 'Dense city, two cluster marks' },
    ],
    note: 'Dense city compares the component’s circle with a count against the same pins with clustering off. Both are the real component; a drawn "stacked" mark does not exist in it.',
  },
  {
    id: 'places-phone',
    number: 5,
    title: 'Places on a phone',
    brief: 'The one surface where the map is the content: a full map with a sheet at three heights.',
    tests: 'E14 map with a sheet, M3 cooperative off, the sheet inset for the credit line',
    forms: ['phone'],
    states: [
      { id: 'peek', label: 'Peek' },
      { id: 'half', label: 'Half, a site selected' },
      { id: 'full', label: 'Full, the tree' },
    ],
  },
  {
    id: 'site',
    number: 6,
    title: 'The site page',
    brief:
      'Four questions in a fixed order: where is it, how do I get in, what is here now, what happened here. A location inside is the same page, narrowed.',
    tests: 'E12 notes second and staff only, E13 a location’s own pin, A6 away assets are not listed here, principle 11 no address in a timeline',
    forms: ['desktop', 'phone'],
    states: [
      { id: 'site', label: 'Head office' },
      { id: 'studio-b', label: 'Narrowed to Studio B' },
    ],
    height: { phone: 1900, desktop: 1040 },
  },
  {
    id: 'standin',
    number: 7,
    title: 'The stand-in, end to end',
    brief:
      'Camera 2 in Studio B fails and goes to the workshop; Loaner camera 4 stands in. One span, said as one sentence on three timelines (#736).',
    tests: 'A11 an asset or a described item, A12 takes the original’s place and nothing else by default, A6 current and usual place',
    forms: ['desktop'],
    states: [
      { id: 'swap', label: 'Swap out' },
      { id: 'during', label: 'During' },
      { id: 'return', label: 'Return' },
      { id: 'after', label: 'Three timelines' },
      { id: 'history', label: 'Swap history' },
    ],
  },
]

export interface FrameOptions {
  frame: string
  state: string
  form: Form
  theme: 'light' | 'dark'
  tilesOff: boolean
  scale: number
}

/** The address of one frame as its own document. */
export function frameUrl(o: FrameOptions): string {
  const p = new URLSearchParams({ frame: o.frame, state: o.state, form: o.form, theme: o.theme })
  if (o.tilesOff) p.set('tiles', 'off')
  if (o.scale !== 1) p.set('scale', String(o.scale))
  return `${location.pathname}?${p.toString()}`
}
