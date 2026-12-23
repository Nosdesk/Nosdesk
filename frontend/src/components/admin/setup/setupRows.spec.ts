import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { FluentBundle, FluentResource } from '@fluent/bundle'
import type { SetupState } from '@nosdesk/core/services/setupService'
import {
  emailItems,
  emailStatus,
  featuresValue,
  importsValue,
  mobileAppValue,
  notificationItems,
  portalSignInValue,
  regionalValue,
  requestFormValue,
  routingDetail,
  setupRows,
  teamValue,
} from './setupRows'

// Setup's values read as the en-US catalogue writes them: each names the
// address, the person or the count, and says only what the facts hold.

const bundle = new FluentBundle('en-US', { useIsolating: false })
bundle.addResource(
  new FluentResource(readFileSync(resolve(__dirname, '../../../../../i18n/locales/en-US/main.ftl'), 'utf8')),
)
const t = (key: string, args?: Record<string, string | number>) => {
  const message = bundle.getMessage(key)
  if (!message?.value) throw new Error(`no message ${key}`)
  return bundle.formatPattern(message.value, args)
}

function state(): SetupState {
  return {
    untouched: true,
    email: {
      addresses: [],
      sends_from: null,
      sending_mode: 'fallback',
      domain_verified: false,
      last_received_at: null,
      last_sent_at: null,
      new_mail_goes_to: { kind: 'triage', trying_out: [] },
      can_forward: false,
      evidence: 'not_checked',
    },
    notifications: { new_request_delivery: [], staff: 1, evidence: 'not_checked' },
    mobile_app: { devices: [] },
    team: { staff_count: 1, staff: [{ uuid: 'u1', name: 'Jess Marlow' }], pending_invites: 0, oldest_invite_at: null },
    regional: { language: 'en-US', time_zone: 'UTC', country: null, currency: null, confirmed_at: null },
    features: { tucked: [], sla_on: false },
    request_form: { enabled: false, email_verification: false },
    portal_sign_in: { providers: [] },
    imports: { completed: 0, last_completed_at: null },
    checked_at: '2026-12-23T00:00:00Z',
  }
}

describe('Email', () => {
  it('says no address is set up and no mail can arrive, on a server with no channel', () => {
    const s = state()
    const items = emailItems(s, t)
    expect(items.map((i) => [i.label, i.values])).toEqual([
      ['Customers write to', ['No address set up yet']],
      ['Replies are sent from', ['No sending address yet, so replies wait']],
      ['New requests wait in', ['Triage, unassigned']],
    ])
    expect(emailStatus(s, t)).toBe('No mail can arrive yet.')
  })

  it('lists every address that is on, and says nothing has arrived', () => {
    const s = state()
    s.email.sends_from = 'support@brightspark.example'
    s.email.addresses = [
      { channel_id: 1, kind: 'imap', name: 'Help', address: 'help@brightspark.example', enabled: true, last_received_at: null },
      { channel_id: 2, kind: 'forward', name: 'Old', address: 'x@in.example', enabled: false, last_received_at: null },
      { channel_id: 3, kind: 'forward', name: 'Jobs', address: 'b-7f3a@in.example', enabled: true, last_received_at: null },
    ]
    expect(emailItems(s, t)[0].values).toEqual(['help@brightspark.example', 'b-7f3a@in.example'])
    expect(emailItems(s, t)[1].values).toEqual(['support@brightspark.example'])
    expect(emailStatus(s, t)).toBe('Nothing has arrived yet.')
  })

  it('says when the last message came and the last reply went', () => {
    const s = state()
    s.email.addresses = [
      { channel_id: 1, kind: 'imap', name: 'Help', address: 'help@brightspark.example', enabled: true, last_received_at: null },
    ]
    s.email.last_received_at = new Date(Date.now() - 2 * 3600_000).toISOString()
    expect(emailStatus(s, t)).toMatch(/^Last message .+\.$/)
    s.email.last_sent_at = new Date(Date.now() - 86_400_000).toISOString()
    expect(emailStatus(s, t)).toMatch(/^Last message .+\. Last reply sent .+\.$/)
  })
})

describe('where new requests go', () => {
  const routed = (s: SetupState) => s.email.new_mail_goes_to

  it('says Triage when no live rule routes, who is told, a way to start routing and how to undo it', () => {
    const s = state()
    s.notifications.new_request_delivery = ['in_app']
    expect(emailItems(s, t)[2]).toMatchObject({ label: 'New requests wait in', values: ['Triage, unassigned'] })
    expect(routingDetail(s, t)).toEqual({
      rules: [],
      trying: [],
      told: "You're told about each one.",
      link: { text: 'Route requests automatically', to: '/admin/rules' },
      undo: 'Turn a rule off and new requests wait in Triage again.',
    })
    s.team.staff_count = 3
    expect(routingDetail(s, t).told).toBe('Everyone on the team is told. Whoever picks one up assigns it.')
  })

  it("doesn't say anyone is told when new requests tell nobody", () => {
    const s = state()
    s.team.staff_count = 3
    expect(routingDetail(s, t).told).toBeUndefined()
  })

  it('names each routing rule with a link, and lists a dry run as trying out, never as routing', () => {
    const s = state()
    s.email.new_mail_goes_to = {
      kind: 'rules',
      rules: [{ id: 7, name: 'Route printers to Facilities', failed_recently: null }],
      trying_out: [{ id: 9, name: 'Route by request type' }],
    }
    expect(emailItems(s, t)[2]).toMatchObject({
      label: 'New requests',
      values: ["Routed by a rule. Anything they don't assign waits in Triage."],
    })
    const r = routingDetail(s, t)
    expect(r.rules).toEqual([{ text: 'Route printers to Facilities', to: '/admin/rules/7', failure: undefined }])
    expect(r.trying).toEqual([
      { text: 'Trying out Route by request type: it records what it would do and assigns nothing.', to: '/admin/rules/9' },
    ])
    expect(r.told).toBeUndefined()
    expect(r.link).toBeUndefined()
    expect(r.undo).toBe('Turn a rule off and new requests wait in Triage again.')

    const triage = state()
    triage.email.new_mail_goes_to = { kind: 'triage', trying_out: [{ id: 9, name: 'Route by request type' }] }
    expect(emailItems(triage, t)[2].values).toEqual(['Triage, unassigned'])
    expect(routingDetail(triage, t).trying).toHaveLength(1)
  })

  it("says which rule couldn't assign requests last week, why, and links to its failures", () => {
    const s = state()
    s.email.new_mail_goes_to = {
      kind: 'rules',
      rules: [
        { id: 7, name: 'Route printers to Facilities', failed_recently: { count: 3, reason: 'no_assignable_team_member' } },
        { id: 8, name: 'Give it to Sam', failed_recently: { count: 1, reason: 'ineligible_assignee' } },
        { id: 11, name: 'Route the rest', failed_recently: { count: 2, reason: 'other' } },
      ],
      trying_out: [],
    }
    expect(emailItems(s, t)[2].values).toEqual(["Routed by 3 rules. Anything they don't assign waits in Triage."])
    expect(routingDetail(s, t).rules.map((r) => r.failure)).toEqual([
      {
        text: "Route printers to Facilities couldn't assign 3 requests in the last week: the team has no one who can work tickets.",
        to: '/admin/rules/activity?rule=7&status=failed',
      },
      {
        text: "Give it to Sam couldn't assign a request in the last week: the person it names can't be assigned tickets.",
        to: '/admin/rules/activity?rule=8&status=failed',
      },
      {
        text: "Route the rest couldn't assign 2 requests in the last week: Rule activity says why.",
        to: '/admin/rules/activity?rule=11&status=failed',
      },
    ])
    expect(routed(s).kind).toBe('rules')
  })

  it('reads in French and Dutch', () => {
    for (const [locale, words] of [
      ['fr-FR', ['Réparties par 2 règles', 'Désactivez une règle']],
      ['nl-NL', ['Verdeeld door 2 regels', 'Zet een regel uit']],
    ] as const) {
      const b = new FluentBundle(locale, { useIsolating: false })
      b.addResource(
        new FluentResource(readFileSync(resolve(__dirname, `../../../../../i18n/locales/${locale}/main.ftl`), 'utf8')),
      )
      const tr = (key: string, args?: Record<string, string | number>) => {
        const message = b.getMessage(key)
        if (!message?.value) throw new Error(`no ${locale} message ${key}`)
        return b.formatPattern(message.value, args)
      }
      const s = state()
      s.email.new_mail_goes_to = {
        kind: 'rules',
        rules: [
          { id: 1, name: 'A', failed_recently: { count: 2, reason: 'no_assignable_team_member' } },
          { id: 2, name: 'B', failed_recently: null },
        ],
        trying_out: [{ id: 3, name: 'C' }],
      }
      expect(emailItems(s, tr)[2].values[0]).toContain(words[0])
      const r = routingDetail(s, tr)
      expect(r.undo).toContain(words[1])
      expect(r.rules[0].failure?.text).toMatch(/^A .+2/)
      expect(r.trying[0].text).toContain('C')
      s.email.new_mail_goes_to = { kind: 'triage', trying_out: [] }
      s.notifications.new_request_delivery = ['email']
      expect(routingDetail(s, tr).told).toBeTruthy()
      expect(routingDetail(s, tr).link?.text).toBeTruthy()
    }
  })
})

describe('Notifications', () => {
  it('lists the ways a new request reaches staff, phone first, or that nobody is told', () => {
    const s = state()
    expect(notificationItems(s, t, 'en-US')[0].values).toEqual(['Nobody is told'])
    s.notifications.new_request_delivery = ['in_app', 'email', 'push']
    expect(notificationItems(s, t, 'en-US')[0].values).toEqual(['On their phone, by email, and inside Nosdesk'])
  })
})

describe('the rows', () => {
  it('names the phones the app is on, or the phone in hand', () => {
    const s = state()
    expect(mobileAppValue(s, t, 'en-US')).toBe('Not installed on a phone')
    s.mobile_app.devices = ['ios', 'android']
    expect(mobileAppValue(s, t, 'en-US')).toBe('Installed on an iPhone and an Android phone')
    expect(mobileAppValue(s, t, 'en-US', true)).toBe('In use on this phone')
  })

  it('names a team of one and counts a bigger one with its invites', () => {
    const s = state()
    expect(teamValue(s, t)).toBe('Jess Marlow only')
    s.team = { staff_count: 4, staff: [], pending_invites: 2, oldest_invite_at: '2026-12-07T12:00:00Z' }
    expect(teamValue(s, t)).toMatch(/^4 staff, 2 invites waiting since .+/)
  })

  it('shows the region and says until it is saved that it was never confirmed', () => {
    const s = state()
    s.regional = { language: 'en-AU', time_zone: 'Australia/Sydney', country: 'AU', currency: 'AUD', confirmed_at: null }
    expect(regionalValue(s, t, 'en-US')).toBe('Australia, Australia/Sydney, Australian English, AUD. Never confirmed')
    s.regional.confirmed_at = '2026-12-14T00:00:00Z'
    expect(regionalValue(s, t, 'en-US')).toBe('Australia, Australia/Sydney, Australian English, AUD')
  })

  it('states the shape: what is tucked away, and whether SLA times tickets', () => {
    const s = state()
    expect(featuresValue(s, t, 'en-US')).toBe('All features shown, SLA timing off')
    s.features = { tucked: ['projects', 'costs'], sla_on: true }
    expect(featuresValue(s, t, 'en-US')).toBe('Projects and Costs tucked away, SLA timing on')
  })

  it('reads the request form, portal sign-in and imports as they are', () => {
    const s = state()
    expect(requestFormValue(s, t)).toBe('Public form off')
    s.request_form = { enabled: true, email_verification: true }
    expect(requestFormValue(s, t)).toBe('On, senders confirm their address first')
    expect(portalSignInValue(s, t, 'en-US')).toBe('Email link')
    s.portal_sign_in.providers = ['Microsoft']
    expect(portalSignInValue(s, t, 'en-US')).toBe('Email link and Microsoft')
    expect(importsValue(s, t)).toBe('Nothing imported')
    s.imports = { completed: 1, last_completed_at: '2026-12-01T00:00:00Z' }
    expect(importsValue(s, t)).toMatch(/^1 import, the last on .+/)
  })

  it('keeps one order, and every row but Mobile app and Features has a way in', () => {
    const rows = setupRows(state(), t)
    expect(rows.map((r) => r.id)).toEqual([
      'mobile-app',
      'team',
      'regional',
      'features',
      'request-form',
      'portal-sign-in',
      'imports',
    ])
    expect(rows.filter((r) => !r.to).map((r) => r.id)).toEqual(['mobile-app', 'features'])
  })
})
