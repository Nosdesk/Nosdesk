/**
 * Settings topics: what a search for a subject should also suggest. Someone
 * typing "email" wants every place email goes (in, out, their own addresses,
 * the notifications it carries), not only the rows with "email" in their
 * name. Someone typing "alerts" wants notifications and SLA warnings.
 *
 * Each topic is hand-written: the words that name it, and the settings and
 * pages that belong to it, each with a few words on why it's there. A search
 * shows its own matches first, then a topic's members as "Related", minus
 * what already matched and minus what this person can't see. Nothing here is
 * guessed from text, so a topic never drags in a page that only shares a
 * word ("assignment" never offers System settings).
 *
 * A topic is named by a whole word or phrase of the query, stems included
 * ("assignments" names `assignment`), never by a prefix: "ema" is still
 * being typed. Words come from `words` here (any language, as the registry's
 * keywords) and from the Fluent message `settings-topic-<id>-words` in the
 * reader's language and en-US, so translators add their own.
 *
 * `settingsTopics.spec.ts` checks every member is in the index and every
 * reason exists in en-US, fr-FR and nl-NL.
 */
import { normalize, stem } from './settingsMatch'

export interface SettingsTopicMember {
  /** An index entry id: `page:<route>` or `setting:<anchor>`. */
  id: string
  /** Fluent message: why it belongs, in a few words. */
  reasonKey: string
}

export interface SettingsTopic {
  id: string
  /** Words and phrases that name the topic. */
  words: readonly string[]
  /** In the order they are suggested. */
  members: readonly SettingsTopicMember[]
}

const m = (id: string, reason: string): SettingsTopicMember => ({ id, reasonKey: `settings-topic-reason-${reason}` })

export const SETTINGS_TOPICS: readonly SettingsTopic[] = [
  {
    id: 'email',
    words: ['email', 'e-mail', 'mail', 'mailbox', 'inbox', 'smtp', 'imap'],
    members: [
      m('setting:setup-email', 'inbound'),
      m('page:/admin/channels', 'inbound'),
      m('setting:channels-email-mailbox', 'inbound'),
      m('setting:channels-forwarding-address', 'inbound'),
      m('page:/admin/inbound/unrouted', 'inbound'),
      m('page:/admin/email', 'outbound'),
      m('setting:email-sending', 'outbound'),
      m('setting:email-suppressions', 'outbound'),
      m('setting:email-auto-ack', 'auto-replies'),
      m('setting:email-requester-ack', 'auto-replies'),
      m('setting:email-security-note', 'outbound'),
      m('setting:profile-emails', 'own-addresses'),
      m('setting:profile-signature', 'signature'),
      m('setting:notifications-channels', 'email-notifications'),
      m('page:/admin/notification-defaults', 'email-notifications'),
      m('setting:guest-org-domains', 'email-domains'),
    ],
  },
  {
    id: 'alerts',
    words: ['alert', 'notification', 'notify', 'notified', 'warning', 'warn', 'reminder', 'bell', 'toast'],
    members: [
      m('setting:notifications-channels', 'your-notifications'),
      m('setting:notifications-interruptions', 'interruptions'),
      m('page:/admin/notification-defaults', 'notification-defaults'),
      m('setting:notification-defaults-ticket', 'notification-defaults'),
      m('setting:notification-push-detail', 'lock-screen'),
      m('setting:sla-policies', 'sla-warnings'),
      m('setting:sla-switch', 'sla-warnings'),
      m('setting:setup-notifications', 'new-requests'),
      m('page:/admin/notices', 'notices'),
    ],
  },
  {
    id: 'assignment',
    words: ['assign', 'assignment', 'assignee', 'routing', 'route', 'round robin', 'dispatch', 'triage', 'auto assign'],
    members: [
      m('page:/admin/rules', 'rules-assign'),
      m('setting:rules-new', 'rules-assign'),
      m('setting:rules-starters', 'starter-rules'),
      m('page:/admin/groups', 'groups'),
      m('setting:groups-new', 'groups'),
      m('setting:setup-notifications', 'triage'),
      m('setting:notifications-channels', 'assigned-notification'),
      m('setting:sla-policies', 'sla-group'),
    ],
  },
  {
    id: 'people',
    words: ['people', 'person', 'user', 'staff', 'agent', 'member', 'invite', 'role', 'requester', 'contact', 'technician'],
    members: [
      m('page:/users', 'team'),
      m('page:/admin/groups', 'groups'),
      m('page:/admin/user-fields', 'user-fields'),
      m('page:/admin/ldap', 'directory'),
      m('page:/admin/requester-sign-in', 'requester-sign-in'),
      m('page:/admin/erasures', 'erasure'),
    ],
  },
  {
    id: 'security',
    words: ['security', 'secure', 'password', '2fa', 'mfa', 'sign in', 'login', 'log in', 'sso', 'passkey', 'session', 'phishing'],
    members: [
      m('setting:security-password', 'your-sign-in'),
      m('setting:security-two-factor', 'your-sign-in'),
      m('setting:security-passkeys', 'your-sign-in'),
      m('setting:security-sessions', 'sessions'),
      m('page:/admin/auth-providers', 'server-sign-in'),
      m('page:/admin/requester-sign-in', 'requester-sign-in'),
      m('page:/admin/api-tokens', 'api-keys'),
      m('page:/admin/audit', 'audit'),
      m('setting:email-security-note', 'phishing'),
    ],
  },
  {
    id: 'branding',
    words: ['brand', 'branding', 'logo', 'colour', 'color', 'favicon', 'theme', 'white label'],
    members: [
      m('setting:branding-app-name', 'workspace-brand'),
      m('setting:branding-logo', 'workspace-brand'),
      m('setting:branding-favicon', 'workspace-brand'),
      m('setting:appearance-theme', 'your-theme'),
      m('page:/admin/widget', 'widget'),
    ],
  },
  {
    id: 'mobile',
    words: ['mobile', 'phone', 'iphone', 'android', 'ios', 'push', 'lock screen'],
    members: [
      m('setting:notifications-channels', 'push-to-phone'),
      m('setting:notification-push-detail', 'lock-screen'),
      m('setting:license-push', 'push-relay'),
      m('setting:security-sessions', 'signed-in-phones'),
    ],
  },
  {
    id: 'integrations',
    words: ['integration', 'integrate', 'connect', 'api', 'webhook', 'plugin', 'extension', 'zapier'],
    members: [
      m('page:/admin/webhooks', 'webhooks'),
      m('page:/admin/api-tokens', 'api-keys'),
      m('page:/admin/plugins', 'plugins'),
      m('page:/admin/teams', 'teams'),
      m('page:/admin/data-import', 'import'),
      m('page:/admin/ldap', 'directory'),
      m('page:/admin/widget', 'widget'),
    ],
  },
  {
    id: 'hours',
    words: ['hours', 'working hours', 'business hours', 'office hours', 'time zone', 'timezone', 'holiday'],
    members: [
      m('setting:language-time-zone', 'your-time-zone'),
      m('setting:regional-time-zone', 'workspace-time-zone'),
      m('setting:sla-calendars', 'working-hours'),
    ],
  },
]

export function topicWordsKey(topic: Pick<SettingsTopic, 'id'>): string {
  return `settings-topic-${topic.id}-words`
}

function stemmedWords(text: string): string[] {
  const n = normalize(text)
  return n ? n.split(' ').map(stem) : []
}

/** Whether `phrase` appears in `query` as whole words, stems compared. */
function containsPhrase(query: string[], phrase: string[]): boolean {
  if (phrase.length === 0 || phrase.length > query.length) return false
  for (let i = 0; i + phrase.length <= query.length; i++) {
    if (phrase.every((w, j) => query[i + j] === w)) return true
  }
  return false
}

/** The topics a query names, in map order. `phrases` gives a topic's words
 *  in the languages searched; by default only those written here. */
export function topicsFor(
  query: string,
  phrases: (topic: SettingsTopic) => readonly string[] = (t) => t.words,
  topics: readonly SettingsTopic[] = SETTINGS_TOPICS,
): SettingsTopic[] {
  const q = stemmedWords(query)
  if (q.length === 0) return []
  return topics.filter((t) => phrases(t).some((p) => containsPhrase(q, stemmedWords(p))))
}
