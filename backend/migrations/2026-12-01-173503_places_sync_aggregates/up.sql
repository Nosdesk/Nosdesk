-- Places' sync aggregates (location 1.2, P5): sites, the locations inside
-- them, and the people to contact at a site. Alone in their migration: the
-- values are only added here and first used by a runtime emit.
ALTER TYPE public.sync_aggregate ADD VALUE IF NOT EXISTS 'site';
ALTER TYPE public.sync_aggregate ADD VALUE IF NOT EXISTS 'site_location';
ALTER TYPE public.sync_aggregate ADD VALUE IF NOT EXISTS 'site_contact';
