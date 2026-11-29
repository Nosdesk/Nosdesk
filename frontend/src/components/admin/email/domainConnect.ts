/**
 * Domain Connect return handling: the DNS provider sends the admin back to the
 * email page with our state token (in `dc_state`, which rides inside the
 * signed redirect URI, or the spec's `state`) and, on failure, an `error`.
 */
import type { LocationQuery } from 'vue-router';
import type { DomainConnectReturn } from '@nosdesk/core/services/workspaceEmailService';

/** Query keys the provider's return adds, removed once read. */
export const RETURN_QUERY_KEYS = ['dc_state', 'state', 'error', 'error_description'] as const;

/** Our state tokens start with the template id. */
const STATE_PREFIX = /^email-(dkim|dmarc)\./;

function first(value: LocationQuery[string] | undefined): string | undefined {
  const v = Array.isArray(value) ? value[0] : value;
  return typeof v === 'string' && v.trim() ? v.trim() : undefined;
}

/** The return in `query`, or null when this page load isn't one. */
export function readReturn(query: LocationQuery): { state: string; error?: string } | null {
  const fromRedirect = first(query.dc_state);
  const fromSpec = first(query.state);
  const state = fromRedirect ?? (fromSpec && STATE_PREFIX.test(fromSpec) ? fromSpec : undefined);
  if (!state) return null;
  const error = first(query.error);
  return error ? { state, error } : { state };
}

/** `query` without the return's keys, for a clean URL. */
export function withoutReturn(query: LocationQuery): LocationQuery {
  const next: LocationQuery = { ...query };
  for (const key of RETURN_QUERY_KEYS) delete next[key];
  return next;
}

/** Which toast to show for a return, and its message key. */
export function outcome(result: DomainConnectReturn): {
  tone: 'success' | 'info' | 'error';
  key: string;
} {
  if (result.error === 'access_denied') return { tone: 'info', key: 'email-domain-connect-cancelled' };
  if (result.error) return { tone: 'error', key: 'email-domain-connect-failed' };
  if (result.service === 'email-dmarc') {
    return result.record_state === 'conflict'
      ? { tone: 'error', key: 'email-domain-connect-dmarc-conflict' }
      : { tone: 'success', key: 'email-domain-connect-dmarc-added' };
  }
  if (result.record_state === 'conflict') return { tone: 'error', key: 'email-domain-dkim-conflict' };
  return result.verification_status === 'verified'
    ? { tone: 'success', key: 'email-domain-connect-verified' }
    : { tone: 'info', key: 'email-domain-connect-pending' };
}
