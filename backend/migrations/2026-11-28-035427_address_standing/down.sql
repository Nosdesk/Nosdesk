-- Rows collapsed by the up migration are in address_migration_review.row_data
-- and are not put back. The role stays: roles are cluster-wide, and another
-- database on the cluster may still use it.
DROP TRIGGER IF EXISTS user_emails_standing_gate ON public.user_emails;
DROP FUNCTION IF EXISTS public.user_emails_standing_gate();
DROP FUNCTION IF EXISTS public.address_claim(uuid, text, text);
DROP FUNCTION IF EXISTS public.address_lock(text[]);

REVOKE ALL ON TABLE public.users FROM nosdesk_address_gate;
REVOKE ALL ON TABLE public.user_emails FROM nosdesk_address_gate;

DROP TABLE IF EXISTS public.address_claim_log;
DROP TABLE IF EXISTS public.address_migration_review;

ALTER TABLE public.user_emails DROP CONSTRAINT IF EXISTS user_emails_email_key_user_uuid_key;
DROP INDEX IF EXISTS public.user_emails_trusted_email_key;
ALTER TABLE public.user_emails DROP COLUMN IF EXISTS email_key;
ALTER TABLE public.user_emails DROP COLUMN IF EXISTS standing;
