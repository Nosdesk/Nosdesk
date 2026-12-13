// Feedback: what a person sends from the Help page (a problem report, a
// feature request or a request for help), their own list of it, and the
// platform admin's list and answers. Mirrors backend/src/handlers/bug_reports.rs.

import apiClient from '../apiClient';

export type FeedbackKind = 'problem' | 'feature' | 'help';
export type FeedbackState = 'received' | 'seen' | 'answered' | 'planned' | 'shipped' | 'declined';

export const FEEDBACK_STATES: readonly FeedbackState[] = [
  'received',
  'seen',
  'answered',
  'planned',
  'shipped',
  'declined',
];

/** The states an answer may come with. */
export const ANSWERING_STATES: readonly FeedbackState[] = ['answered', 'planned', 'shipped', 'declined'];
/** The states that name a release. */
export const RELEASE_STATES: readonly FeedbackState[] = ['planned', 'shipped'];

export interface BugReportBreadcrumb {
  /** "route" or "api". */
  category: string;
  ts: number;
  summary: string;
}

/** The page a problem was seen on and the steps before it. Problems only. */
export interface ProblemContext {
  url: string;
  breadcrumbs: BugReportBreadcrumb[];
  user_agent?: string;
  viewport?: { w: number; h: number };
}

export interface SendFeedback {
  kind: FeedbackKind;
  body: string;
  /** The search that led here, when one did. */
  query?: string;
  session_id: string;
  build_sha: string;
  occurred_at: string;
  context?: ProblemContext;
}

/** One request as the person who sent it sees it. */
export interface OwnFeedback {
  id: number;
  kind: FeedbackKind;
  body: string;
  query: string | null;
  state: FeedbackState;
  state_changed_at: string | null;
  answer: string | null;
  answered_at: string | null;
  link: string | null;
  release_version: string | null;
  received_at: string;
}

/** A request in the platform admin's list. */
export interface BugReportRow {
  id: number;
  workspace_id: number;
  user_uuid: string | null;
  session_id: string;
  description: string;
  url: string | null;
  breadcrumbs: BugReportBreadcrumb[];
  build_sha: string;
  user_agent: string | null;
  viewport: { w: number; h: number } | null;
  occurred_at: string;
  received_at: string;
  kind: FeedbackKind;
  query: string | null;
  state: FeedbackState;
  state_changed_at: string | null;
  answer: string | null;
  answered_at: string | null;
  link: string | null;
  release_version: string | null;
}

/** The whole answer at once: an absent answer, link or release clears it. */
export interface FeedbackAnswer {
  state: FeedbackState;
  answer?: string | null;
  link?: string | null;
  release_version?: string | null;
}

export interface BugReportsQuery {
  limit?: number;
  offset?: number;
  state?: FeedbackState;
}

export const feedbackService = {
  /** Send one request. Answers with the row as Your requests shows it. */
  async send(payload: SendFeedback): Promise<OwnFeedback> {
    const { data } = await apiClient.post<OwnFeedback>('/feedback', payload);
    return data;
  },

  /** What the signed-in person sent in this workspace, newest first. */
  async mine(): Promise<OwnFeedback[]> {
    const { data } = await apiClient.get<{ requests: OwnFeedback[] }>('/feedback/mine');
    return data.requests;
  },
};

export const bugReportsService = {
  /** Newest-first requests across every workspace. Operator-only on the
   *  backend (`require_platform_admin`); the caller should gate the UI too. */
  async list(query: BugReportsQuery = {}): Promise<BugReportRow[]> {
    const params: Record<string, string> = {};
    if (query.limit != null) params.limit = String(query.limit);
    if (query.offset != null) params.offset = String(query.offset);
    if (query.state != null) params.state = query.state;
    const { data } = await apiClient.get<BugReportRow[]>('/admin/bug-reports', { params });
    return data;
  },

  /** Set a request's state and answer. The sender sees it in Your requests
   *  and gets the answer by email. */
  async answer(id: number, answer: FeedbackAnswer): Promise<BugReportRow> {
    const { data } = await apiClient.put<BugReportRow>(`/admin/bug-reports/${id}`, answer);
    return data;
  },
};
