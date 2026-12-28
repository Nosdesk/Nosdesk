/**
 * Webhook Types
 * For external integration webhooks
 */

export interface Webhook {
  uuid: string;
  name: string;
  url: string;
  secret_preview: string;
  events: string[];
  enabled: boolean;
  headers: Record<string, string> | null;
  created_at: string;
  updated_at: string;
  last_triggered_at: string | null;
  failure_count: number;
  disabled_reason: string | null;
}

export interface WebhookCreated {
  uuid: string;
  name: string;
  url: string;
  secret: string; // Full secret - only shown once!
  events: string[];
}

export interface CreateWebhookRequest {
  name: string;
  url: string;
  events: string[];
  headers?: Record<string, string>;
}

export interface UpdateWebhookRequest {
  name?: string;
  url?: string;
  events?: string[];
  enabled?: boolean;
  headers?: Record<string, string>;
  regenerate_secret?: boolean;
}

export interface WebhookDelivery {
  uuid: string;
  event_type: string;
  response_status: number | null;
  duration_ms: number | null;
  error_message: string | null;
  delivered_at: string | null;
  created_at: string;
  attempt_number: number;
}

export interface WebhookEvent {
  value: string;
  /** Fluent key for the event's human label. Consumers resolve
   * this via `t()` or `translate()`. Categories are translated
   * separately (see WebhooksView.vue). */
  labelKey: string;
  /** Fluent key for the category header label. */
  categoryKey: string;
  /** Category slug used for grouping events together in the
   * WEBHOOK_EVENT_CATEGORIES map. Stable across locales. */
  category: string;
}

export const WEBHOOK_EVENTS: WebhookEvent[] = [
  { value: 'ticket.created',        labelKey: 'admin-webhooks-event-ticket-created',        categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'ticket.updated',        labelKey: 'admin-webhooks-event-ticket-updated',        categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'ticket.deleted',        labelKey: 'admin-webhooks-event-ticket-deleted',        categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'ticket.linked',         labelKey: 'admin-webhooks-event-ticket-linked',         categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'ticket.unlinked',       labelKey: 'admin-webhooks-event-ticket-unlinked',       categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'ticket.sla_breached',   labelKey: 'admin-webhooks-event-ticket-sla-breached',   categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'ticket.place_changed',  labelKey: 'admin-webhooks-event-ticket-place-changed',  categoryKey: 'admin-webhooks-category-tickets',       category: 'Tickets' },
  { value: 'comment.added',         labelKey: 'admin-webhooks-event-comment-added',         categoryKey: 'admin-webhooks-category-comments',      category: 'Comments' },
  { value: 'comment.deleted',       labelKey: 'admin-webhooks-event-comment-deleted',       categoryKey: 'admin-webhooks-category-comments',      category: 'Comments' },
  { value: 'attachment.added',      labelKey: 'admin-webhooks-event-attachment-added',      categoryKey: 'admin-webhooks-category-attachments',   category: 'Attachments' },
  { value: 'attachment.deleted',    labelKey: 'admin-webhooks-event-attachment-deleted',    categoryKey: 'admin-webhooks-category-attachments',   category: 'Attachments' },
  { value: 'asset.created',         labelKey: 'admin-webhooks-event-asset-created',         categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.linked',          labelKey: 'admin-webhooks-event-asset-linked',          categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.unlinked',        labelKey: 'admin-webhooks-event-asset-unlinked',        categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.updated',         labelKey: 'admin-webhooks-event-asset-updated',         categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.deleted',         labelKey: 'admin-webhooks-event-asset-deleted',         categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.record_created',  labelKey: 'admin-webhooks-event-asset-record-created',  categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.record_updated',  labelKey: 'admin-webhooks-event-asset-record-updated',  categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.record_deleted',  labelKey: 'admin-webhooks-event-asset-record-deleted',  categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.moved',           labelKey: 'admin-webhooks-event-asset-moved',           categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.standin_started', labelKey: 'admin-webhooks-event-asset-standin-started', categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'asset.standin_ended',   labelKey: 'admin-webhooks-event-asset-standin-ended',   categoryKey: 'admin-webhooks-category-assets',        category: 'Assets' },
  { value: 'site.created',          labelKey: 'admin-webhooks-event-site-created',          categoryKey: 'admin-webhooks-category-places',        category: 'Places' },
  { value: 'site.updated',          labelKey: 'admin-webhooks-event-site-updated',          categoryKey: 'admin-webhooks-category-places',        category: 'Places' },
  { value: 'site.archived',         labelKey: 'admin-webhooks-event-site-archived',         categoryKey: 'admin-webhooks-category-places',        category: 'Places' },
  { value: 'site.restored',         labelKey: 'admin-webhooks-event-site-restored',         categoryKey: 'admin-webhooks-category-places',        category: 'Places' },
  { value: 'project.assigned',      labelKey: 'admin-webhooks-event-project-assigned',      categoryKey: 'admin-webhooks-category-projects',      category: 'Projects' },
  { value: 'project.unassigned',    labelKey: 'admin-webhooks-event-project-unassigned',    categoryKey: 'admin-webhooks-category-projects',      category: 'Projects' },
  { value: 'documentation.created', labelKey: 'admin-webhooks-event-documentation-created', categoryKey: 'admin-webhooks-category-documentation', category: 'Documentation' },
  { value: 'documentation.updated', labelKey: 'admin-webhooks-event-documentation-updated', categoryKey: 'admin-webhooks-category-documentation', category: 'Documentation' },
  { value: 'user.created',          labelKey: 'admin-webhooks-event-user-created',          categoryKey: 'admin-webhooks-category-users',         category: 'Users' },
  { value: 'user.updated',          labelKey: 'admin-webhooks-event-user-updated',          categoryKey: 'admin-webhooks-category-users',         category: 'Users' },
  { value: 'user.deleted',          labelKey: 'admin-webhooks-event-user-deleted',          categoryKey: 'admin-webhooks-category-users',         category: 'Users' },
  { value: 'person.erased',         labelKey: 'admin-webhooks-event-person-erased',         categoryKey: 'admin-webhooks-category-users',         category: 'Users' },
];

// Group events by category
export const WEBHOOK_EVENT_CATEGORIES = WEBHOOK_EVENTS.reduce((acc, event) => {
  if (!acc[event.category]) {
    acc[event.category] = [];
  }
  acc[event.category].push(event);
  return acc;
}, {} as Record<string, WebhookEvent[]>);
