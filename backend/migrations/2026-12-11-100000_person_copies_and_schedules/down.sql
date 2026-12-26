-- Stripped values are not restored; readers handle both shapes.
DROP INDEX IF EXISTS public.comments_raw_source_retention_idx;
DROP INDEX IF EXISTS public.notifications_archived_idx;
DROP INDEX IF EXISTS public.channel_messages_headers_retention_idx;
DROP INDEX IF EXISTS public.outbound_emails_body_retention_idx;
ALTER TABLE public.outbound_emails DROP COLUMN IF EXISTS body_pruned_at;
UPDATE public.data_class_column_entries SET class = 'identity'
WHERE (table_name = 'comments' AND column_name = 'channel_metadata')
   OR (table_name = 'notifications' AND column_name IN ('title', 'body'));
DROP INDEX IF EXISTS public.notifications_actor_idx;
ALTER TABLE public.notifications DROP COLUMN IF EXISTS actor_uuid;
SELECT public.address_install_contact_guards();
