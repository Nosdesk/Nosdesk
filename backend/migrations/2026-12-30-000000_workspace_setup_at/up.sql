-- When the workspace part of the setup flow was done: the first admin to
-- finish or leave it (where requests arrive, the team, bringing data in)
-- stamps it, and nobody after them is walked through it again. Null until
-- then. A person's own part is user_preferences.setup_flow_at.
ALTER TABLE public.site_settings ADD COLUMN workspace_setup_at timestamptz;

-- Every workspace that exists when this lands counts as set up. A backfill,
-- not a change anyone made: triggers off, so the audit log (NDX01) and
-- updated_at are left alone. The row's own creation time, not now(), so an
-- upgrade in place and an upgrade restore of the same backup give the same
-- rows.
ALTER TABLE public.site_settings DISABLE TRIGGER USER;
UPDATE public.site_settings SET workspace_setup_at = created_at;
ALTER TABLE public.site_settings ENABLE TRIGGER USER;
