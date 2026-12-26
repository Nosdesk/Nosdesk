import axios from 'axios'

import type { ArticleHit, RequestTypeOption } from '@/components/requester/types'
import type { PublicNotice } from '@nosdesk/core/services/noticeService'
// Customer-portal API calls. Thin wrappers over the portal axios client; the
// shapes mirror what the backend `/api/portal` handlers return.
import portalApi from './api'
import type { CommentContentFormat, CommentRenderKind } from '@nosdesk/core/types/comment'

export type StateCategory =
  | 'triage'
  | 'backlog'
  | 'active'
  | 'in_review'
  | 'done'
  | 'cancelled'
  | 'merged'

export interface PortalState {
  name: string
  category: StateCategory
}

export interface PortalTicket {
  id: number
  /** The request's number, as the requester quotes it and its URL carries. */
  number: number
  uuid: string
  title: string
  priority: string
  workflow_state_id: number
  created: string
  modified: string
  closed: string | null
  /** Who opened it, when that isn't the viewer. */
  requested_by?: string
  /** Where an approval stands; absent when none is involved. */
  approval_state?: 'pending' | 'approved' | 'declined' | 'skipped'
  state: PortalState | null
  /** In the list: when someone else last replied. */
  last_reply_at?: string
  /** In the list: that reply is newer than the viewer's last look. */
  unread_reply?: boolean
}

export interface PortalAttachment {
  id: number
  name: string
  file_size: number | null
  mime_type: string | null
}

export interface PortalComment {
  id: number
  content: string
  content_format: CommentContentFormat
  render_kind: CommentRenderKind | null
  new_content: string | null
  quoted_content: string | null
  created_at: string
  author: { name: string; avatar_url: string | null; is_staff: boolean; is_you: boolean; erased?: boolean }
  attachments: PortalAttachment[]
}

/** The requester's answer to "is it fixed?". */
export interface PortalRating {
  rating: 'good' | 'bad'
  comment: string | null
}

/** Someone on a request: the requester and the people added to it. */
export interface PortalParticipant {
  uuid: string
  name: string
  /** Only shown to the requester. */
  email: string | null
  is_requester: boolean
}

export interface PortalTicketDetail {
  ticket: PortalTicket
  comments: PortalComment[]
  /** The viewer's own answer, if they gave one. */
  rating: PortalRating | null
  /** Whether the viewer requested it (only they answer "is it fixed?"). */
  is_requester: boolean
  participants: PortalParticipant[]
  /** False when it's only shared with the viewer's organisation (read only). */
  can_reply: boolean
  /** The number of the request it was merged into, when the viewer can see it. */
  merged_into: number | null
  /** Where the job is, as text, when it is one of the requester's client's
   *  places; null (or absent from an older server) otherwise. No pin. */
  place?: PortalPlaceText | null
}

/** A ticket's place as its requester reads it: the name path and the address
 *  copied with it. */
export interface PortalPlaceText {
  label: string
  address: string | null
}

/** A place the Where field on a new request offers. */
export interface PortalPlaceChoice {
  site_id: number
  /** A location inside the site; null for the site itself. */
  location_id: number | null
  /** The name path: "Head office › Level 2 › Boardroom". */
  label: string
}

export interface PortalMe {
  uuid: string
  name: string
  email: string | null
  effective_locale: string
  /** A session opened from a request's email link reaches that request alone. */
  scope?: { kind: 'full' } | { kind: 'ticket'; ticket_number: number | null }
  /** False when the workspace signed an account in (its sign-in, the widget,
   *  Teams): that session can't change the account beyond the workspace. */
  manages_account?: boolean
}

/** Closed means resolved, cancelled or merged into another request. */
export function isClosed(ticket: PortalTicket): boolean {
  const category = ticket.state?.category
  return category === 'done' || category === 'cancelled' || category === 'merged'
}

/** Merged into another request, where its conversation continues. */
export function isMerged(ticket: PortalTicket): boolean {
  return ticket.state?.category === 'merged'
}

/** Request a passwordless sign-in link. Always resolves (uniform response). */
export async function requestMagicLink(email: string): Promise<void> {
  await portalApi.post('/auth/magic-link', { email })
}

/** Whether the workspace offers sign-in with its own provider. */
export interface PortalSso {
  enabled: boolean
  /** The button text: "Microsoft", "Google" or the admin's own. */
  label?: string
  kind?: 'entra' | 'google' | 'oidc'
  /** Self-hosted: `/login` takes a password, so the page links to it. */
  password?: boolean
}

export async function getSso(): Promise<PortalSso> {
  const { data } = await portalApi.get<PortalSso>('/auth/sso')
  return data
}

/** Full-page navigation target that starts sign-in with the provider. */
export const SSO_START_URL = '/api/portal/auth/sso/start'

/** Sign in with the 6-digit code from the sign-in email. */
/** Sign in with the token from a sign-in email's link (the button's POST). */
export async function signInWithLink(token: string): Promise<void> {
  await portalApi.post('/auth/callback', { token })
}

export async function signInWithCode(email: string, code: string): Promise<void> {
  await portalApi.post('/auth/code', { email, code })
}

export async function getMe(): Promise<PortalMe> {
  const { data } = await portalApi.get<PortalMe>('/me')
  return data
}

/** The signed-in person's own account (`GET /account`). */
export interface PortalAccount {
  uuid: string
  name: string
  email: string | null
  pronouns: string | null
  /** Their own choice; absent means the workspace default. */
  locale?: string | null
  timezone?: string | null
  effective_locale?: string
  effective_timezone?: string
  /** What they manage here, as the server decides. */
  sections: { name: boolean; password: boolean; authenticator: boolean; passkeys: boolean }
}

/** The fields `PATCH /account` takes. An empty locale or timezone clears it. */
export interface PortalAccountUpdate {
  name?: string
  pronouns?: string
  locale?: string
  timezone?: string
}

export async function getAccount(): Promise<PortalAccount> {
  const { data } = await portalApi.get<PortalAccount>('/account')
  return data
}

export async function updateAccount(update: PortalAccountUpdate): Promise<void> {
  await portalApi.patch('/account', update)
}

export async function signOut(): Promise<void> {
  await portalApi.post('/logout')
}

/** The signed-in customer's own tickets. */
export async function listMyTickets(): Promise<PortalTicket[]> {
  const { data } = await portalApi.get<PortalTicket[]>('/tickets')
  return data
}

/** One of the customer's tickets with its customer-visible thread. */
export async function getMyTicket(id: number): Promise<PortalTicketDetail> {
  const { data } = await portalApi.get<PortalTicketDetail>(`/tickets/${id}`)
  return data
}

/** One of the customer's tickets by its number, as its URL carries it. */
export async function getMyTicketByNumber(number: number): Promise<PortalTicketDetail> {
  const { data } = await portalApi.get<PortalTicketDetail>(`/tickets/by-number/${number}`)
  return data
}

/** Open a new ticket; the description (and any files) become the first
 *  comment, and `place` (one of `listPlaces`) is where the job is. */
export async function createMyTicket(
  title: string,
  description: string,
  attachmentIds: number[] = [],
  categoryId: number | null = null,
  place: Pick<PortalPlaceChoice, 'site_id' | 'location_id'> | null = null,
): Promise<PortalTicket> {
  const { data } = await portalApi.post<PortalTicket>('/tickets', {
    title,
    description,
    attachment_ids: attachmentIds,
    category_id: categoryId,
    ...(place ? { place: { site_id: place.site_id, location_id: place.location_id } } : {}),
  })
  return data
}

/** The places the Where field offers, the one chosen last first; empty when
 *  the requester sees none, and the form then has no Where field. */
export async function listPlaces(): Promise<PortalPlaceChoice[]> {
  const { data } = await portalApi.get<{ places: PortalPlaceChoice[] }>('/places')
  return data.places
}

/** What a requester can pick when opening a request (empty when none). */
export async function listRequestTypes(): Promise<RequestTypeOption[]> {
  const { data } = await portalApi.get<RequestTypeOption[]>('/request-types')
  return data
}

/** Reply on one of the customer's own tickets. */
export async function replyToMyTicket(
  id: number,
  content: string,
  attachmentIds: number[] = [],
  stillNeedsHelp = false,
): Promise<void> {
  await portalApi.post(`/tickets/${id}/comments`, {
    content,
    attachment_ids: attachmentIds,
    still_needs_help: stillNeedsHelp,
  })
}

/** The requester says it's fixed: closes an open request and records it. */
export async function resolveMyTicket(id: number, comment?: string): Promise<void> {
  await portalApi.post(`/tickets/${id}/resolve`, { comment: comment ?? null })
}

/** Stage a file for the next reply or request; returns its id. */
export async function uploadFile(file: File): Promise<PortalAttachment> {
  const form = new FormData()
  form.append('file', file)
  const { data } = await portalApi.post<PortalAttachment>('/files', form, {
    headers: { 'Content-Type': 'multipart/form-data' },
  })
  return data
}

/** Download URL for a file on a public comment (portal-authenticated). */
export function attachmentUrl(ticketId: number, attachmentId: number): string {
  return `/api/portal/tickets/${ticketId}/attachments/${attachmentId}`
}

/** Public help articles matching `q` (the same search the help centre uses).
 *  Rejects when the workspace's knowledge base is off. */
export async function searchHelpArticles(q: string): Promise<ArticleHit[]> {
  const { data } = await axios.get<ArticleHit[]>('/api/public/docs/search', {
    params: { q },
    withCredentials: false,
  })
  return data
}

/** The requester adds someone to their request by email. The answer names
 *  only the address and whether it was added; refetch the request for its
 *  people. */
export async function addParticipant(id: number, email: string): Promise<void> {
  await portalApi.post<{ email: string; added: boolean }>(`/tickets/${id}/participants`, {
    email,
  })
}

/** Remove someone from a request (or leave it yourself). */
export async function removeParticipant(id: number, userUuid: string): Promise<void> {
  await portalApi.delete(`/tickets/${id}/participants/${userUuid}`)
}

/** The live known-issue notice and whether the requester follows its incident. */
export async function getNotice(): Promise<{ notice: PublicNotice | null; following: boolean }> {
  const { data } = await portalApi.get<{ notice: PublicNotice | null; following: boolean }>('/notice')
  return data
}

/** Follow the incident behind a notice instead of filing a duplicate. */
export async function followNotice(id: number): Promise<void> {
  await portalApi.post(`/notices/${id}/follow`)
}

/** The requester is looking at this request now (the page is visible). */
export async function markSeen(id: number): Promise<void> {
  await portalApi.post(`/tickets/${id}/seen`)
}

/** A request waiting for (or decided by) the signed-in approver. */
export interface PortalApproval {
  ticket_id: number
  ticket_number: number
  title: string
  request_type: string | null
  requester_name: string | null
  description: string | null
  created_at: string
  approval_state: 'pending' | 'approved' | 'declined' | 'skipped' | null
  approvers: {
    uuid: string
    name: string
    decision: 'approved' | 'declined' | 'skipped' | null
    comment: string | null
  }[]
}

export interface PortalApprovalDetail {
  approval: PortalApproval
  /** The viewer's own answer, if they've given one. */
  mine: { decision: 'approved' | 'declined' | 'skipped' | null; comment: string | null }
  can_decide: boolean
}

export async function listMyApprovals(): Promise<PortalApproval[]> {
  const { data } = await portalApi.get<{ approvals: PortalApproval[] }>('/approvals')
  return data.approvals
}

export async function getMyApproval(ticketId: number): Promise<PortalApprovalDetail> {
  const { data } = await portalApi.get<PortalApprovalDetail>(`/approvals/${ticketId}`)
  return data
}

export async function decideApproval(
  ticketId: number,
  approve: boolean,
  comment?: string,
): Promise<void> {
  await portalApi.post(`/approvals/${ticketId}`, {
    decision: approve ? 'approve' : 'decline',
    comment: comment || null,
  })
}
