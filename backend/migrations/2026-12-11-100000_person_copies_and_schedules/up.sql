-- Copies of a person: kept by key, and kept for a set time.
--
-- A notification names who acted by key (`notifications.actor_uuid`), so an
-- erasure finds the notifications a person caused as well as those sent to
-- them. Its title and body hold no one's name: a mention in a preview is a
-- key, and readers fill in the name (`services::notifications::mentions`).
-- A comment's channel record no longer keeps the To and Cc of the mail it
-- came from, nor the name and address an import found for its author.
--
-- The retention jobs get the indexes they walk, and an outbound row records
-- when its body and headers went.

-- ============ Who acted, by key ============
ALTER TABLE public.notifications
    ADD COLUMN actor_uuid uuid REFERENCES public.users(uuid) ON DELETE CASCADE;
CREATE INDEX notifications_actor_idx ON public.notifications (actor_uuid)
    WHERE actor_uuid IS NOT NULL;
-- Every user column of a workspace table keeps a contact in its home.
SELECT public.address_install_contact_guards();

-- Earlier notifications: the person who acted is the actor of the event
-- each was derived from, or the actor its deliveries carried. Only people:
-- system, plugin and support actors have no row.
UPDATE public.notifications n
SET actor_uuid = s.actor_uuid
FROM public.sync_actions s
WHERE n.source_sync_id IS NOT NULL
  AND n.actor_uuid IS NULL
  AND s.sync_id = n.source_sync_id
  AND s.actor_kind = 'user'
  AND s.actor_uuid IS NOT NULL
  AND EXISTS (SELECT 1 FROM public.users u WHERE u.uuid = s.actor_uuid);

UPDATE public.notifications n
SET actor_uuid = (d.payload -> 'actor' ->> 'uuid')::uuid
FROM public.notification_deliveries d
WHERE n.actor_uuid IS NULL
  AND d.notification_id = n.id
  AND d.workspace_id = n.workspace_id
  AND COALESCE(d.payload -> 'actor' ->> 'kind', 'user') = 'user'
  AND (d.payload -> 'actor' ->> 'uuid') ~ '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
  AND EXISTS (SELECT 1 FROM public.users u
              WHERE u.uuid = (d.payload -> 'actor' ->> 'uuid')::uuid);

-- A notification's title and body are content now: a person in them is a key.
UPDATE public.data_class_column_entries SET class = 'content'
WHERE table_name = 'notifications' AND column_name IN ('title', 'body');

-- ============ History of notifications ============
-- A `notification.created` event names its actor by key alone, and its body
-- is the key form readers name. Earlier events lose the actor's name and
-- photo, and their body, which named people as text. Only `data` changes:
-- `occurred_at` is untouched, so no row moves between partitions, and every
-- trigger on `sync_actions` fires on INSERT only, so nothing is replayed.
UPDATE public.sync_actions
SET data = jsonb_set(
        CASE WHEN jsonb_typeof(data -> 'actor') = 'object'
             THEN jsonb_set(data, '{actor}', (data -> 'actor') - 'name' - 'avatar_thumb')
             ELSE data END,
        '{body}', 'null'::jsonb)
WHERE aggregate = 'notification'
  AND event_type = 'notification.created'
  AND ((data -> 'actor') ? 'name'
       OR (data -> 'actor') ? 'avatar_thumb'
       OR jsonb_typeof(data -> 'body') = 'string');

-- ============ A comment's channel record ============
-- The To and Cc of inbound mail went unread: whoever was copied in is a
-- watcher, by key. An imported reply's author is its key, or the
-- placeholder with the source's id for them; the name and address the
-- import found go. `set_updated_at` is off so the rewrite moves no comment.
ALTER TABLE public.comments DISABLE TRIGGER set_updated_at;
UPDATE public.comments
SET channel_metadata = CASE
        WHEN jsonb_typeof(channel_metadata -> 'import') = 'object'
        THEN jsonb_set(channel_metadata - 'recipients', '{import}',
                       (channel_metadata -> 'import') - 'author_name' - 'author_email')
        ELSE channel_metadata - 'recipients' END
WHERE jsonb_typeof(channel_metadata) = 'object'
  AND (channel_metadata ? 'recipients'
       OR (channel_metadata -> 'import') ? 'author_name'
       OR (channel_metadata -> 'import') ? 'author_email');
ALTER TABLE public.comments ENABLE TRIGGER set_updated_at;

UPDATE public.data_class_column_entries SET class = 'content'
WHERE table_name = 'comments' AND column_name = 'channel_metadata';

-- ============ Retention ============
-- When an outbound row's body and headers were let go, 90 days after it
-- was queued; such a row is never sent again.
ALTER TABLE public.outbound_emails ADD COLUMN body_pruned_at timestamptz;
CREATE INDEX outbound_emails_body_retention_idx ON public.outbound_emails (created_at)
    WHERE body_pruned_at IS NULL;
-- Inbound headers still held, by age.
CREATE INDEX channel_messages_headers_retention_idx ON public.channel_messages (received_at)
    WHERE raw_metadata ? 'headers';
-- Archived notifications, by when they were archived.
CREATE INDEX notifications_archived_idx ON public.notifications (archived_at)
    WHERE archived_at IS NOT NULL;
-- Comments whose original message is still stored, by age.
CREATE INDEX comments_raw_source_retention_idx ON public.comments (created_at)
    WHERE raw_source_uri IS NOT NULL;
