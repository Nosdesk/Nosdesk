-- Clients' sync aggregate (location 1.2, P14). Alone in its migration: the
-- value is only added here and first used by a runtime emit.
ALTER TYPE public.sync_aggregate ADD VALUE IF NOT EXISTS 'client';
