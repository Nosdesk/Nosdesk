import { describe, expect, it } from 'vitest'
import { feedbackIssueUrl, issueBody, issueTitle, NOSDESK_ISSUES_NEW_URL } from '@/utils/feedbackIssue'

// Self-hosted "Send to Nosdesk" builds a link and nothing more: a prefilled
// new public issue the administrator reads and posts by hand.

describe('the prefilled issue', () => {
  it('opens a new issue on the public repository with the words and the version', () => {
    const url = new URL(feedbackIssueUrl({ body: 'Surveys after a ticket closes\nwith a score', query: 'csat' }, '1.2.0'))
    expect(`${url.origin}${url.pathname}`).toBe(NOSDESK_ISSUES_NEW_URL)
    expect(url.searchParams.get('title')).toBe('Feature request: Surveys after a ticket closes')
    const body = url.searchParams.get('body') ?? ''
    expect(body).toContain('Surveys after a ticket closes\nwith a score')
    expect(body).toContain('Searched for: csat')
    expect(body).toContain('Nosdesk version: 1.2.0')
  })

  it('carries only what it is given: no person, workspace or page', () => {
    const body = issueBody({ body: 'Quiet hours' }, '1.2.0')
    expect(body).not.toMatch(/workspace|user|https?:\/\//i)
    expect(body).not.toContain('Searched for')
  })

  it('keeps the title and body short enough for a URL', () => {
    const long = 'x'.repeat(10_000)
    expect(Array.from(issueTitle({ body: long })).length).toBeLessThanOrEqual(100)
    expect(feedbackIssueUrl({ body: long }, '1.2.0').length).toBeLessThan(7000)
  })

  it('keeps a non-Latin request short enough for a URL GitHub accepts', () => {
    // 4000 CJK characters are 36 KB once encoded.
    const url = feedbackIssueUrl({ body: '漢'.repeat(4000) }, '1.2.0')
    expect(url.length).toBeLessThan(7000)
    const body = new URL(url).searchParams.get('body') ?? ''
    expect(body.startsWith('漢漢漢')).toBe(true)
    expect(body).toContain('…')
    expect(body).toContain('Nosdesk version: 1.2.0')
  })

  it('names an unknown version rather than leaving it blank', () => {
    expect(issueBody({ body: 'A thing' }, '')).toContain('Nosdesk version: unknown')
  })
})
