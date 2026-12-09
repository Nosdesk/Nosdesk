-- Sync history names people by key.
--
-- A `user.*` change is now recorded as `{ "uuid": .. }` alone and readers
-- send the person's current row (backend/src/sync/user_rows.rs), and
-- `created_via` on `ticket.created` and `comment.created` keeps its source
-- and subject but no longer the sender's address or name: the ticket's
-- requester and the comment's author are already its keys. Past rows are
-- brought to the same shape here.
--
-- Only `data` is updated. `occurred_at` is untouched, so no row moves
-- between partitions, and every trigger on `sync_actions` fires on INSERT
-- only (notify, the webhook, notification and rule outboxes), so nothing is
-- replayed. No row is deleted, so `oldest_retained_sync_id` and
-- `resync_required` are unaffected. The one audited table written,
-- `webhook_deliveries`, is written with its audit trigger off.

UPDATE public.sync_actions
SET data = jsonb_build_object('uuid', COALESCE(data -> 'uuid', to_jsonb(aggregate_id)))
WHERE aggregate = 'user'
  AND event_type IN ('user.created', 'user.updated', 'user.soft_deleted', 'user.restored', 'user.erased')
  AND data - 'uuid' <> '{}'::jsonb;

UPDATE public.sync_actions
SET data = jsonb_set(data, '{created_via}', (data -> 'created_via') - 'from_email' - 'from_name')
WHERE event_type IN ('ticket.created', 'comment.created')
  AND jsonb_typeof(data -> 'created_via') = 'object'
  AND (data -> 'created_via' ? 'from_email' OR data -> 'created_via' ? 'from_name');

-- A `user.*` webhook delivery row now keeps the key alone too, and each
-- attempt sends the person's current row. Rows written before stored the
-- whole row the endpoint was sent; they are brought to the same shape, with
-- the audit trigger off so no new audit row repeats them, and so are the
-- audit trail's snapshots of them. The table goes first, so a row the
-- retention prune deletes later can't write its old payload back.
ALTER TABLE public.webhook_deliveries DISABLE TRIGGER tr_audit_webhook_deliveries;
UPDATE public.webhook_deliveries
SET payload = jsonb_set(payload, '{data}', jsonb_build_object('uuid', payload -> 'data' -> 'uuid'))
WHERE event_type IN ('user.created', 'user.updated')
  AND jsonb_typeof(payload -> 'data') = 'object'
  AND (payload -> 'data') - 'uuid' <> '{}'::jsonb;
ALTER TABLE public.webhook_deliveries ENABLE TRIGGER tr_audit_webhook_deliveries;

UPDATE public.audit_log
SET before_jsonb = CASE
        WHEN before_jsonb ->> 'event_type' IN ('user.created', 'user.updated')
         AND jsonb_typeof(before_jsonb -> 'payload' -> 'data') = 'object'
        THEN jsonb_set(before_jsonb, '{payload,data}',
                       jsonb_build_object('uuid', before_jsonb -> 'payload' -> 'data' -> 'uuid'))
        ELSE before_jsonb END,
    after_jsonb = CASE
        WHEN after_jsonb ->> 'event_type' IN ('user.created', 'user.updated')
         AND jsonb_typeof(after_jsonb -> 'payload' -> 'data') = 'object'
        THEN jsonb_set(after_jsonb, '{payload,data}',
                       jsonb_build_object('uuid', after_jsonb -> 'payload' -> 'data' -> 'uuid'))
        ELSE after_jsonb END
WHERE table_name = 'webhook_deliveries'
  AND (before_jsonb ->> 'event_type' IN ('user.created', 'user.updated')
       OR after_jsonb ->> 'event_type' IN ('user.created', 'user.updated'));
