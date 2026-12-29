/**
 * Setup's words, from its facts. The page shows each part of the workspace as
 * a label and its current value, one state line where the product has
 * evidence, and a way in (`account-and-settings-1.2/01-plan.md` section 6).
 * Values name themselves: an address, a name, a count. Nothing is scored,
 * nothing is "incomplete", and a line the product can't back isn't written.
 */
import type { SetupDelivery, SetupState } from '@nosdesk/core/services/setupService'
import { formatDate, formatRelativeTime } from '@nosdesk/core/utils/dateUtils'
import { countryName } from '@/components/admin/regional/regionalDraft'

export type Translate = (key: string, args?: Record<string, string | number>) => string

/** One label and its value inside a section. */
export interface SetupItem {
  label: string
  /** One value per line: an address list stacks. */
  values: string[]
  /** An address or other long value: under its label, not beside it. */
  wide?: boolean
}

/** A row in the list under the two main sections: a title, one value and a
 *  way in. */
export interface SetupRow {
  /** Anchor on the page (`/admin/setup#setup-<id>`). */
  id: string
  title: string
  value: string
  to?: string
}

/** Where each part is changed. */
export const SETUP_LINKS = {
  email: '/admin/channels',
  sending: '/admin/email',
  notifications: '/admin/notification-defaults',
  team: '/users',
  regional: '/admin/regional',
  requestForm: '/admin/guest-access',
  portalSignIn: '/admin/requester-sign-in',
  imports: '/admin/data-import',
  rules: '/admin/rules',
} as const

const DELIVERY_ORDER: SetupDelivery[] = ['push', 'email', 'in_app']

/** "a, b and c" in the reader's language. */
function list(items: string[], locale?: string): string {
  try {
    return new Intl.ListFormat(locale, { style: 'long', type: 'conjunction' }).format(items)
  } catch {
    return items.join(', ')
  }
}

/** The phrase with its first letter as a sentence starts. */
function sentenceStart(phrase: string, locale?: string): string {
  return phrase.charAt(0).toLocaleUpperCase(locale) + phrase.slice(1)
}

function languageName(tag: string, locale?: string): string {
  try {
    return new Intl.DisplayNames(locale, { type: 'language' }).of(tag) ?? tag
  } catch {
    return tag
  }
}

export function emailItems(s: SetupState, t: Translate): SetupItem[] {
  const addresses = s.email.addresses
    .filter((a) => a.enabled && a.address)
    .map((a) => a.address as string)
  return [
    {
      label: t('setup-email-write-to'),
      values: addresses.length > 0 ? addresses : [t('setup-email-no-address')],
      wide: true,
    },
    {
      label: t('setup-email-sent-from'),
      values: [s.email.sends_from ?? t('setup-email-no-sender')],
      wide: true,
    },
    newMailItem(s, t),
  ]
}

/** Where a new request goes, from the live rules: Triage, or the rules that
 *  route it. */
function newMailItem(s: SetupState, t: Translate): SetupItem {
  const goes = s.email.new_mail_goes_to
  if (goes.kind === 'rules') {
    return {
      label: t('setup-email-new-requests'),
      values: [t('setup-email-new-mail-rules', { count: goes.rules.length })],
      wide: true,
    }
  }
  return { label: t('setup-email-new-mail'), values: [t('setup-email-new-mail-triage')], wide: true }
}

/** A line of text with a way in. */
export interface SetupLink {
  text: string
  to: string
}

/** One routing rule, named, and what went wrong with it lately. */
export interface SetupRoutingRule extends SetupLink {
  /** It couldn't assign some requests in the last week: why, with a way
   *  into its failures in Rule activity. */
  failure?: SetupLink
}

/** Under the Email card: the rules that route new requests (each a link),
 *  rules being tried out, who is told when nothing routes, that turning a
 *  rule off undoes it, and a way to start routing. Outside the card's own
 *  link, since each of these links somewhere else. */
export interface SetupRouting {
  rules: SetupRoutingRule[]
  trying: SetupLink[]
  /** Who is told about a request nothing routes. */
  told?: string
  link?: SetupLink
  /** Every routing choice is a rule, and turning it off undoes it. */
  undo: string
}

export const ruleLink = (id: number) => `/admin/rules/${id}`
export const ruleFailuresLink = (id: number) => `/admin/rules/activity?rule=${id}&status=failed`

const FAILURE_REASON_KEYS = {
  no_assignable_team_member: 'setup-email-rule-failed-no-team-member',
  ineligible_assignee: 'setup-email-rule-failed-ineligible',
  other: 'setup-email-rule-failed-other',
} as const

export function routingDetail(s: SetupState, t: Translate): SetupRouting {
  const goes = s.email.new_mail_goes_to
  // An answer cached before the server listed dry runs has none.
  const trying = (goes.trying_out ?? []).map((r) => ({
    text: t('setup-email-rule-trying-out', { rule: r.name }),
    to: ruleLink(r.id),
  }))
  const undo = t('setup-email-routing-undo')
  if (goes.kind === 'rules') {
    return {
      rules: goes.rules.map((r) => ({
        text: r.name,
        to: ruleLink(r.id),
        failure: r.failed_recently
          ? {
              text: t('setup-email-rule-failed', {
                rule: r.name,
                count: r.failed_recently.count,
                reason: t(FAILURE_REASON_KEYS[r.failed_recently.reason] ?? FAILURE_REASON_KEYS.other),
              }),
              to: ruleFailuresLink(r.id),
            }
          : undefined,
      })),
      trying,
      undo,
    }
  }
  // Who is told, unless nobody is: the Notifications card says so then.
  const told =
    s.notifications.new_request_delivery.length === 0
      ? undefined
      : t(s.team.staff_count <= 1 ? 'setup-email-new-mail-triage-solo' : 'setup-email-new-mail-triage-team')
  return {
    rules: [],
    trying,
    told,
    link: { text: t('setup-email-route-link'), to: SETUP_LINKS.rules },
    undo,
  }
}

/** The Email section's state line: what was last seen, or that nothing has
 *  been yet. */
export function emailStatus(s: SetupState, t: Translate): string {
  const { last_received_at: received, last_sent_at: sent } = s.email
  if (!received) {
    return s.email.addresses.some((a) => a.enabled)
      ? t('setup-email-nothing-yet')
      : t('setup-email-not-set-up')
  }
  const lines = [t('setup-email-last-message', { when: formatRelativeTime(received) })]
  if (sent) lines.push(t('setup-email-last-reply', { when: formatRelativeTime(sent) }))
  return lines.join(' ')
}

export function notificationItems(s: SetupState, t: Translate, locale?: string): SetupItem[] {
  const ways = DELIVERY_ORDER.filter((d) => s.notifications.new_request_delivery.includes(d)).map(
    (d) => t(`setup-notifications-by-${d.replace('_', '-')}`),
  )
  return [
    {
      label: t('setup-notifications-new-requests'),
      values: [ways.length > 0 ? sentenceStart(list(ways, locale), locale) : t('setup-notifications-nobody')],
    },
  ]
}

function phone(platform: string, t: Translate): string {
  return platform === 'ios' ? t('setup-app-iphone') : t('setup-app-android')
}

export function mobileAppValue(s: SetupState, t: Translate, locale?: string, inApp = false): string {
  if (inApp) return t('setup-app-in-use')
  const devices = s.mobile_app.devices
  if (devices.length === 0) return t('setup-app-none')
  return t('setup-app-installed', { phones: list(devices.map((d) => phone(d, t)), locale) })
}

export function teamValue(s: SetupState, t: Translate): string {
  const { staff_count: count, staff, pending_invites: pending, oldest_invite_at: oldest } = s.team
  const who =
    count === 1 && staff[0] ? t('setup-team-only', { name: staff[0].name }) : t('setup-team-staff', { count })
  if (pending === 0 || !oldest) return who
  return t('setup-team-with-invites', { team: who, count: pending, since: formatDate(oldest) })
}

export function regionalValue(s: SetupState, t: Translate, locale?: string): string {
  const r = s.regional
  const parts = [
    r.country ? countryName(r.country, locale) : null,
    r.time_zone,
    languageName(r.language, locale),
    r.currency,
  ].filter((p): p is string => !!p)
  const value = parts.join(', ')
  return r.confirmed_at ? value : t('setup-regional-never-set', { values: value })
}

export function featuresValue(s: SetupState, t: Translate, locale?: string): string {
  const sla = s.features.sla_on ? t('setup-features-sla-on') : t('setup-features-sla-off')
  if (s.features.tucked.length === 0) return t('setup-features-all-shown', { sla })
  const names = s.features.tucked.map((k) => t(`setup-feature-${k}`))
  return t('setup-features-tucked', { names: list(names, locale), sla })
}

export function requestFormValue(s: SetupState, t: Translate): string {
  if (!s.request_form.enabled) return t('setup-form-off')
  return s.request_form.email_verification ? t('setup-form-on-confirmed') : t('setup-form-on')
}

export function portalSignInValue(s: SetupState, t: Translate, locale?: string): string {
  const providers = s.portal_sign_in.providers
  if (providers.length === 0) return t('setup-sign-in-email-link')
  return t('setup-sign-in-with', { providers: list(providers, locale) })
}

export function importsValue(s: SetupState, t: Translate): string {
  const { completed, last_completed_at: last } = s.imports
  if (completed === 0 || !last) return t('setup-imports-none')
  return t('setup-imports-done', { count: completed, last: formatDate(last) })
}

/** The rows under Email and Notifications, in the page's fixed order. */
export function setupRows(
  s: SetupState,
  t: Translate,
  opts: { locale?: string; inApp?: boolean } = {},
): SetupRow[] {
  const { locale, inApp = false } = opts
  return [
    { id: 'mobile-app', title: t('setup-app-title'), value: mobileAppValue(s, t, locale, inApp) },
    { id: 'team', title: t('setup-team-title'), value: teamValue(s, t), to: SETUP_LINKS.team },
    {
      id: 'regional',
      title: t('setup-regional-title'),
      value: regionalValue(s, t, locale),
      to: SETUP_LINKS.regional,
    },
    // The Features page comes with the workspace shape's F5 slice; until
    // then the row states the shape and has no way in.
    { id: 'features', title: t('setup-features-title'), value: featuresValue(s, t, locale) },
    {
      id: 'request-form',
      title: t('setup-form-title'),
      value: requestFormValue(s, t),
      to: SETUP_LINKS.requestForm,
    },
    {
      id: 'portal-sign-in',
      title: t('setup-sign-in-title'),
      value: portalSignInValue(s, t, locale),
      to: SETUP_LINKS.portalSignIn,
    },
    { id: 'imports', title: t('setup-imports-title'), value: importsValue(s, t), to: SETUP_LINKS.imports },
  ]
}
