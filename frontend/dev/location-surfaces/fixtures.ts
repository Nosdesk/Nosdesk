/**
 * Fixture data for the design test page. Two stories from the plan, with
 * invented people and street numbers:
 *
 * - On The Go Plumbing, a sole trader whose jobs are at customers' homes.
 *   He never meets a tree, a client or the word "site".
 * - iBase Broadcast Systems: studios, a workshop, a van with no fixed
 *   address, and Loaner camera 4 standing in for Camera 2 in Studio B.
 *
 * Two more workspaces exist only for the Places switcher: one organisation
 * with three sites, and an MSP with four clients.
 */
import type { MapPin } from '@/components/location/types'

// On The Go Plumbing

export interface Job {
  id: string
  number: number
  title: string
  /** The time as the day list shows it, or `null` for an unscheduled job. */
  time: string | null
  size: 'S' | 'M' | 'L'
  requester: string
  /** The requester as a row has room for. */
  short: string
  day: 'Today' | 'Tomorrow' | 'Later'
  /** The town, when the job has a place. */
  town: string | null
  /** The street line, when the job has a place. */
  street: string | null
  pin: MapPin | null
}

const exact = { precision: 'house', placeConfirmed: true } as const

export const JOBS: Job[] = [
  {
    id: 'j412', number: 412, title: 'Leaking tap in the laundry', time: '9:30', size: 'M',
    requester: 'Priya Raman', short: 'Priya R', day: 'Today', town: 'Windsor', street: '27 Earl St',
    pin: { id: 'j412', label: 'Leaking tap in the laundry', address: '27 Earl St, Windsor VIC 3181', lat: -37.8552, lon: 144.9938, ...exact },
  },
  {
    id: 'j413', number: 413, title: 'Hot water service', time: '11:00', size: 'L',
    requester: 'Bill Harkness', short: 'Bill H', day: 'Today', town: 'Prahran', street: '8 Clarke St',
    pin: { id: 'j413', label: 'Hot water service', address: '8 Clarke St, Prahran VIC 3181', lat: -37.8497, lon: 144.9968, ...exact },
  },
  {
    id: 'j415', number: 415, title: 'Blocked drain at the side gate', time: '1:30', size: 'M',
    requester: 'Mei Lin', short: 'Mei L', day: 'Today', town: 'St Kilda', street: 'Robe St',
    pin: { id: 'j415', label: 'Blocked drain at the side gate', address: 'Robe St, St Kilda VIC 3182', lat: -37.8643, lon: 144.979, precision: 'street', placeConfirmed: true },
  },
  {
    id: 'j416', number: 416, title: 'Quote for the second bathroom', time: null, size: 'S',
    requester: 'Dana Kovac', short: 'Dana K', day: 'Today', town: null, street: null, pin: null,
  },
  {
    id: 'j418', number: 418, title: 'Replace the cistern', time: '8:00', size: 'M',
    requester: 'Tom Abara', short: 'Tom A', day: 'Tomorrow', town: 'Richmond', street: '3 Lennox St',
    pin: { id: 'j418', label: 'Replace the cistern', address: '3 Lennox St, Richmond VIC 3121', lat: -37.8216, lon: 144.9951, ...exact },
  },
  {
    id: 'j419', number: 419, title: 'Gas fitting for the new cooktop', time: '2:00', size: 'L',
    requester: 'Ines Duarte', short: 'Ines D', day: 'Tomorrow', town: 'South Yarra', street: '52 Darling St',
    pin: { id: 'j419', label: 'Gas fitting for the new cooktop', address: '52 Darling St, South Yarra VIC 3141', lat: -37.8402, lon: 144.9925, ...exact },
  },
  {
    id: 'j421', number: 421, title: 'Rainwater tank overflow', time: null, size: 'S',
    requester: 'Colm Brady', short: 'Colm B', day: 'Later', town: 'Elwood', street: null,
    pin: { id: 'j421', label: 'Rainwater tank overflow', address: 'Elwood VIC 3184', lat: -37.8822, lon: 144.9843, precision: 'locality', locality: 'Elwood' },
  },
]

/** The job on the phone, in each state of its place. */
export const JOB_PINS: Record<'exact' | 'street' | 'town', MapPin> = {
  exact: JOBS[0].pin!,
  street: { id: 'j412', label: 'Earl St, Windsor VIC 3181', address: 'Earl St, Windsor VIC 3181', lat: -37.8556, lon: 144.9945, precision: 'street', placeConfirmed: true },
  town: { id: 'j412', label: 'Windsor VIC 3181', address: 'Windsor VIC 3181', lat: -37.8559, lon: 144.9925, precision: 'locality', locality: 'Windsor' },
}

// Sites

export interface Inside {
  name: string
  assets: number
  children?: Inside[]
}

export interface Site {
  id: string
  name: string
  /** The town, or `null` for a site with no fixed address. */
  town: string | null
  address: string | null
  /** The facts under the name, already in words; a zero is left out. */
  counts: string
  pin: MapPin | null
  notes?: string
  inside?: Inside[]
}

export interface Client {
  id: string
  name: string
  counts: string
  sites: Site[]
}

function site(id: string, name: string, town: string, address: string, counts: string, lat: number, lon: number, more: Partial<Site> = {}): Site {
  return { id, name, town, address, counts, pin: { id, label: name, address, lat, lon, ...exact }, ...more }
}

export const HEAD_OFFICE = site('ho', 'Head office', 'Southbank', '40 Moray St, Southbank VIC 3006', '28 assets · 3 open tickets · 1 stand-in', -37.8262, 144.962, {
  notes: 'Loading dock is on Hancock St. Ask for Sam at reception. The goods lift is out until January, so allow for the stairs.',
  inside: [
    {
      name: 'Level 1', assets: 11,
      children: [
        { name: 'Reception', assets: 2 },
        { name: 'Studio A', assets: 5 },
        { name: 'Studio B', assets: 4 },
      ],
    },
    {
      name: 'Level 2', assets: 14,
      children: [
        { name: 'Control room', assets: 8 },
        { name: 'Edit suites', assets: 6 },
      ],
    },
    { name: 'Rack room', assets: 3 },
  ],
})

export const WORKSHOP = site('ws', 'Workshop', 'Port Melbourne', '5 Bridge St, Port Melbourne VIC 3207', '9 assets · 1 open ticket', -37.8395, 144.925, {
  inside: [
    { name: 'Bench', assets: 3 },
    { name: 'Loan shelf', assets: 6 },
  ],
})

export const IBASE_SITES: Site[] = [
  HEAD_OFFICE,
  WORKSHOP,
  site('wh', 'Warehouse', 'Laverton North', '18 Fitzgerald Rd, Laverton North VIC 3026', '13 assets', -37.8357, 144.7975),
  { id: 'van', name: 'OB van 1', town: null, address: null, counts: '7 assets', pin: null },
]

export const ORG_SITES: Site[] = [
  site('d1', 'Williamstown clinic', 'Williamstown', '61 Ferguson St, Williamstown VIC 3016', '14 assets · 2 open tickets', -37.861, 144.895),
  site('d2', 'Yarraville clinic', 'Yarraville', '9 Anderson St, Yarraville VIC 3013', '11 assets', -37.816, 144.89),
  site('d3', 'Altona clinic', 'Altona', '102 Pier St, Altona VIC 3018', '8 assets · 1 open ticket', -37.868, 144.83),
]

export const MSP_CLIENTS: Client[] = [
  {
    id: 'acme', name: 'Acme Plumbing Supplies', counts: '3 sites · 41 assets',
    sites: [
      site('a1', 'Head office', 'Richmond', '14 Church St, Richmond VIC 3121', '28 assets · 3 open tickets', -37.823, 144.998),
      site('a2', 'Warehouse', 'Laverton North', '7 Boundary Rd, Laverton North VIC 3026', '13 assets', -37.8357, 144.7975),
      { id: 'a3', name: 'Van 3', town: null, address: null, counts: '', pin: null },
    ],
  },
  {
    id: 'bolt', name: 'Bolt Electrical', counts: '1 site · 9 assets',
    sites: [site('b1', 'Depot', 'Brooklyn', '220 Geelong Rd, Brooklyn VIC 3012', '9 assets', -37.817, 144.842)],
  },
  { id: 'dental', name: 'Harbour Dental', counts: '3 sites · 33 assets', sites: ORG_SITES },
  {
    id: 'school', name: 'Northside Primary', counts: '1 site · 64 assets',
    sites: [
      { id: 's1', name: 'Campus', town: 'Coburg', address: 'Bell St, Coburg VIC 3058', counts: '64 assets · 2 open tickets', pin: { id: 's1', label: 'Campus', address: 'Bell St, Coburg VIC 3058', lat: -37.744, lon: 144.965, precision: 'street', placeConfirmed: true } },
    ],
  },
  {
    id: 'ours', name: 'Our places', counts: '1 site · 12 assets',
    sites: [site('o1', 'Office', 'Collingwood', '30 Peel St, Collingwood VIC 3066', '12 assets', -37.804, 144.988)],
  },
]

/** A city's worth of sites close together, for the cluster comparison. */
export const DENSE_PINS: MapPin[] = [
  ['c1', 'Head office, 120 Collins St', -37.8146, 144.9703],
  ['c2', 'Annex, 101 Collins St', -37.8141, 144.9712],
  ['c3', 'Level 9, 90 Flinders Ln', -37.8158, 144.9697],
  ['c4', 'Print room, Russell St', -37.8139, 144.9689],
  ['c5', 'Docklands depot', -37.8166, 144.9458],
  ['c6', 'Docklands store', -37.8176, 144.9471],
  ['c7', 'Southbank studio', -37.823, 144.965],
  ['c8', 'Carlton clinic', -37.8001, 144.9671],
  ['c9', 'Lygon St shop', -37.7992, 144.9668],
  ['c10', 'Fitzroy workshop', -37.7984, 144.9785],
  ['c11', 'East Melbourne rooms', -37.8136, 144.9845],
  ['c12', 'North Melbourne depot', -37.8025, 144.9478],
].map(([id, label, lat, lon]) => ({ id: id as string, label: label as string, lat: lat as number, lon: lon as number, ...exact }))

// The stand-in (#736)

export interface TimelineRow {
  date: string
  /** The entry moved the asset to a lifecycle state: the one mark the gutter holds. */
  moved?: boolean
  text: string
  /** Short facts, joined by middle dots. A fact with `link` reads as a link. */
  facts: Array<{ text: string; link?: boolean }>
}

export const OPEN_TICKETS = [
  { number: 506, title: 'Lens fault on Camera 2', where: 'Studio B', who: 'Kim Doan' },
  { number: 511, title: 'Projector won’t wake', where: 'Level 2', who: 'Sam Okafor' },
  { number: 517, title: 'Badge reader offline', where: 'Reception', who: '' },
]

export const ASSETS_BY_LOCATION = [
  {
    location: 'Studio A',
    assets: [
      { name: 'Camera 3', tag: 'CAM-013', facts: 'Deployed' },
      { name: 'Camera 4', tag: 'CAM-014', facts: 'Deployed' },
      { name: 'Teleprompter', tag: 'TPR-001', facts: 'Deployed' },
    ],
  },
  {
    location: 'Studio B',
    assets: [
      { name: 'Camera 1', tag: 'CAM-011', facts: 'Deployed' },
      { name: 'Loaner camera 4', tag: 'CAM-L04', facts: 'Deployed · stand-in' },
      { name: 'Vision mixer', tag: 'VMX-002', facts: 'Deployed' },
      { name: 'Studio monitor', tag: 'MON-021', facts: 'Deployed' },
    ],
  },
  {
    location: 'Reception',
    assets: [
      { name: 'Badge reader', tag: 'ACC-004', facts: 'Deployed' },
      { name: 'Front desk PC', tag: 'PC-031', facts: 'Deployed' },
    ],
  },
]

const t506 = { text: '#506', link: true }

export const SITE_TIMELINE: TimelineRow[] = [
  { date: '23 Nov', text: 'Camera 2 left for repair. Loaner camera 4 standing in', facts: [{ text: 'Studio B' }, t506] },
  { date: '17 Nov', text: '#498 Replace UPS batteries', facts: [{ text: 'Done' }, { text: 'Rack room' }] },
  { date: '2 Nov', text: 'Vision mixer arrived from Warehouse', facts: [{ text: 'Studio B' }] },
  { date: '14 Oct', text: 'Added to Nosdesk', facts: [] },
]

export const STANDIN_TIMELINES: Array<{ title: string; sub: string; during: TimelineRow[]; after: TimelineRow[] }> = [
  {
    title: 'Camera 2',
    sub: 'CAM-012 · the original',
    during: [
      { date: '23 Nov', text: 'Left for repair. Loaner camera 4 standing in', facts: [{ text: 'Studio B → Workshop' }, t506] },
      { date: '23 Nov', moved: true, text: 'Moved to In repair', facts: [{ text: 'Lens fault' }] },
    ],
    after: [
      { date: '7 Dec', text: 'Returned to Studio B. Stand-in ended', facts: [{ text: 'Head office', link: true }, { text: 'Loaner camera 4', link: true }, t506] },
      { date: '7 Dec', moved: true, text: 'Moved to Deployed', facts: [] },
    ],
  },
  {
    title: 'Loaner camera 4',
    sub: 'CAM-L04 · the stand-in',
    during: [{ date: '23 Nov', text: 'Standing in for Camera 2', facts: [{ text: 'Head office › Studio B', link: true }, t506] }],
    after: [{ date: '7 Dec', text: 'Stand-in ended. Returned to Loan shelf', facts: [{ text: 'Camera 2', link: true }, { text: '14 days' }] }],
  },
  {
    title: 'Head office',
    sub: 'Southbank · the site',
    during: [{ date: '23 Nov', text: 'Camera 2 left for repair. Loaner camera 4 standing in', facts: [{ text: 'Studio B' }, t506] }],
    after: [{ date: '7 Dec', text: 'Camera 2 back in Studio B. Loaner camera 4 left', facts: [{ text: '14 days' }, t506] }],
  },
]

export const SWAP_HISTORY = [
  { original: 'Camera 2', standin: 'Loaner camera 4', where: 'Studio B', from: '23 Nov', to: '7 Dec', days: '14 days', ticket: '#506' },
  { original: 'Vision mixer', standin: 'Rental from Videocraft, serial 88214', where: 'Studio B', from: '2 Sep', to: '9 Sep', days: '7 days', ticket: '#431' },
  { original: 'Camera 3', standin: 'Loaner camera 4', where: 'Studio A', from: '11 Jun', to: '2 Jul', days: '21 days', ticket: '#377' },
]
