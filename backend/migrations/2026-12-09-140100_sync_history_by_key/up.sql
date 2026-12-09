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
-- `resync_required` are unaffected. No audited table is written.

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
