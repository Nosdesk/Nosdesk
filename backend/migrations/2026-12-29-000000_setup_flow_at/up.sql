-- When this person finished or left the setup flow (docs/plans/onboarding-1.2
-- /10-setup-flow.md): null until they do, and while null the app offers it
-- on their first landing. Everyone who exists when this lands is set to now,
-- so an upgrade never sends existing people through it; people created
-- afterwards start at null (the column has no default, and the
-- trg_users_auto_create_preferences trigger inserts only the user's uuid).
ALTER TABLE public.user_preferences ADD COLUMN setup_flow_at timestamptz;

-- A backfill, not a change anyone made: keep it out of the audit log, as
-- other backfills do (NDX01).
ALTER TABLE public.user_preferences DISABLE TRIGGER USER;
UPDATE public.user_preferences SET setup_flow_at = now();
ALTER TABLE public.user_preferences ENABLE TRIGGER USER;
