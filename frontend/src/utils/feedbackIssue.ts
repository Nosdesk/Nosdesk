/**
 * Self-hosted "Send to Nosdesk": a feature request passed on as a new public
 * GitHub issue, prefilled in the admin's browser. The admin reads it and
 * posts it under their own account; this server makes no call of its own.
 *
 * The issue carries the request's words, the search that led to it, and the
 * Nosdesk version. Never who sent it, their workspace, the page, or anything
 * else from the row.
 */

/** Where Nosdesk's public issues live. */
export const NOSDESK_ISSUES_NEW_URL = 'https://github.com/Nosdesk/Nosdesk/issues/new'

/** Longest title, in characters. */
const MAX_TITLE = 80
/** Longest body once URL-encoded, so the URL stays well inside what
 *  browsers and GitHub accept. Non-Latin text encodes to many times its
 *  length, so the limit is on the encoded form. */
const MAX_ENCODED_BODY = 6000

export interface IssueRequest {
  body: string
  query?: string | null
}

function clip(text: string, max: number): string {
  const chars = Array.from(text)
  return chars.length <= max ? text : `${chars.slice(0, max - 1).join('').trimEnd()}…`
}

/** `text` cut to fit `maxEncoded` once URL-encoded, ending in an ellipsis
 *  when cut. Cuts whole characters, never inside one. */
function clipEncoded(text: string, maxEncoded: number): string {
  if (encodeURIComponent(text).length <= maxEncoded) return text
  const room = maxEncoded - encodeURIComponent('…').length
  let used = 0
  let out = ''
  for (const ch of text) {
    const cost = encodeURIComponent(ch).length
    if (used + cost > room) break
    used += cost
    out += ch
  }
  return `${out.trimEnd()}…`
}

/** The issue title: the request's first line. */
export function issueTitle(request: IssueRequest): string {
  const firstLine = request.body.trim().split('\n')[0]?.trim() ?? ''
  return `Feature request: ${clip(firstLine, MAX_TITLE)}`
}

/** The issue body, in English for the maintainers who read it. */
export function issueBody(request: IssueRequest, version: string): string {
  const lines = [clipEncoded(request.body.trim(), MAX_ENCODED_BODY), '']
  if (request.query?.trim()) {
    lines.push(`Searched for: ${clip(request.query.trim(), 200)}`)
  }
  lines.push(`Nosdesk version: ${version || 'unknown'}`)
  lines.push('', 'Passed on from a self-hosted Nosdesk server by its administrator.')
  return lines.join('\n')
}

/** The new-issue URL, prefilled. Opening it sends nothing until the admin
 *  posts the issue themselves. */
export function feedbackIssueUrl(request: IssueRequest, version: string): string {
  const params = new URLSearchParams({
    title: issueTitle(request),
    body: issueBody(request, version),
  })
  return `${NOSDESK_ISSUES_NEW_URL}?${params.toString()}`
}
